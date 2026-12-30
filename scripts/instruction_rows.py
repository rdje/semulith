"""What the generators of instruction tables share: a row per encoding, with its diagram, its effect and its time.

`scripts/gen_thumb.py` (Armv6-M) and `scripts/gen_avr.py` (AVR) each read a definition in this form and write the decoder's patterns and one Rust
function for each row. A definition says what an instruction does in a small language of values, conditions and effects. Most of it is the same for
every processor: names, numbers, `let`, `when`, flags, rules. That part is here, once. What only one processor has is in its own generator, as a
subclass of `Code`.

Refused here: two rows that share an encoding, unless the wider one names the narrower one in `see`; a `see` that is not true; two rows with one
name; a name that nothing binds; a field that no rule reads, unless the row says `(ignored ...)`.
"""
from __future__ import annotations

import re
import subprocess
import sys
from collections.abc import Callable
from dataclasses import dataclass, field
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_sexp_schema as Schema  # noqa: E402
import sexp as S  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
KEYWORDS = ("yield", "in", "break")  # names of instructions that Rust keeps for itself


class Refused(Exception):
    """The definition is not one that a processor can be made of."""


@dataclass
class Diagram:
    length: int  # 16 or 32
    mask: int  # the bits that decide
    value: int
    should_mask: int  # the bits that ought to have a value, in the manual's own words
    should_value: int
    fields: dict[str, list[tuple[int, int]]]  # name -> its pieces from the top, each with its lowest bit and its width


@dataclass
class Row:
    name: str
    page: str
    syntax: str
    encoding: str
    diagram: Diagram
    see: tuple[str, ...]
    ignored: tuple[str, ...]
    cycles: S.Sexp
    effect: S.Sexp
    form: S.Sexp  # the whole row, for what only one processor has
    read: set[str] = field(default_factory=set)

    @property
    def rust(self) -> str:
        return self.name.replace("-", "_") + ("_" if self.name in KEYWORDS else "")

    def width(self, name: str) -> int:
        return sum(width for _, width in self.diagram.fields.get(name, ()))

    def extract(self, name: str) -> str:
        """The Rust text that takes the field out of `op`."""
        parts, room = [], self.width(name)
        for low, width in self.diagram.fields[name]:
            room -= width
            shift = low - room
            moved = "op" if shift == 0 else f"(op >> {shift})" if shift > 0 else f"(op << {-shift})"
            parts.append(f"{moved} & {(1 << width) - 1 << room:#x}")
        return " | ".join(parts)


@dataclass
class Definition:
    rows: list[Row]
    rules: dict[str, tuple[list[str], S.Sexp]]  # name -> what it takes, and its effect
    forms: list[S.Sexp]  # its files


def need(condition: bool, text: str) -> None:
    if not condition:
        raise Refused(text)


def bare(text: str) -> str:
    """The text without a pair of parentheses around the whole of it."""
    while text.startswith("(") and text.endswith(")"):
        depth = 0
        for i, c in enumerate(text):
            depth += (c == "(") - (c == ")")
            if depth == 0:
                break
        if i != len(text) - 1:
            break
        text = text[1:-1]
    return text


# ---------------------------------------------------------------------------- the definition

def every(form: S.Sexp, name: str) -> tuple[str, ...]:
    return tuple(str(child[1]) for child in S.children(form, name))


def first(form: S.Sexp, name: str) -> S.Sexp | None:
    found = S.children(form, name)
    return found[0][1] if found else None


def row(form: S.Sexp, diagram: Callable[[str, str], Diagram]) -> Row:
    name = str(first(form, "name"))
    cycles = [c for c in (first(form, "cycles"), first(form, "cycles-by")) if c is not None]
    need(len(cycles) == 1, f"{name}: a row has (cycles ...) or (cycles-by ...)")
    return Row(name, first(form, "page"), first(form, "syntax"), first(form, "encoding"), diagram(first(form, "encoding"), name), every(form, "see"),
               every(form, "ignored"), cycles[0], first(form, "effect"), form)


def read(source: Path) -> str:
    """A definition is one file, or all files of one folder."""
    files = sorted(source.glob("*.sexp")) if source.is_dir() else [source]
    return "\n".join(file.read_text(encoding="utf-8") for file in files)


def load(text: str, where: str, schema: Path, diagram: Callable[[str, str], Diagram]) -> Definition:
    faults = Schema.validate_text(text, *Schema.load_schema(schema), where)
    need(not faults, "; ".join(faults[:3]))
    forms = S.parse(text, where)
    need(bool(forms) and all(S.head(form) == "instructions" for form in forms), f"{where}: (instructions ...), once for each file")
    need(len({str(first(form, "id")) for form in forms}) == 1, f"{where}: the files have more than one id")
    of_all = [form for whole in forms for form in S.children(whole, "rule")]
    rules = {str(first(f, "name")): (list(every(f, "takes")), first(f, "effect")) for f in of_all}
    need(len(rules) == len(of_all), "two rules have one name")
    rows = [row(form, diagram) for whole in forms for form in S.children(whole, "instruction")]
    names = [r.name for r in rows]
    need(len(set(names)) == len(names), "two rows have one name")
    for r in rows:
        for other in r.see:
            need(other in names, f"{r.name}: see {other}, which is no row")
    disjoint(rows)
    # The decoder takes the first row that fits: the one with more fixed bits, and before it every row that it names in `see`.
    return Definition(in_order(sorted(rows, key=lambda r: (-r.diagram.length, -bin(r.diagram.mask).count("1"), r.name))), rules, forms)


def in_order(rows: list[Row]) -> list[Row]:
    """The rows in this order, but none before a row that it names in `see`: two that share an encoding may each have a bit that the other one leaves open."""
    names, placed, waiting = {r.name: r for r in rows}, {}, set()

    def place(row: Row) -> None:
        if row.name in placed:
            return
        need(row.name not in waiting, f"{row.name}: its `see` leads back to itself")
        waiting.add(row.name)
        for other in row.see:
            place(names[other])
        placed[row.name] = row

    for row in rows:
        place(row)
    return list(placed.values())


def disjoint(rows: list[Row]) -> None:
    """Two rows share an encoding only if the wider one names the narrower one."""
    for i, a in enumerate(rows):
        for b in rows[i + 1:]:
            if a.diagram.length != b.diagram.length:
                continue
            shared = (a.diagram.value ^ b.diagram.value) & a.diagram.mask & b.diagram.mask == 0
            for wide, narrow in ((a, b), (b, a)):
                need(narrow.name not in wide.see or shared, f"{wide.name}: see {narrow.name}, and they share no encoding")
            need(not shared or (b.name in a.see) != (a.name in b.see),
                 f"{a.name} and {b.name} share an encoding, and not exactly one names the other")


# ---------------------------------------------------------------------------- one row's function

class Code:
    """The lines of one row's function. A subclass adds what only its processor has: words to these tables, and `special_value` and `special_effect`."""

    # The Rust text of a value. Those in FOLDED take two or more operands and are folded from the left.
    FOLDED = {
        "add": "{}.wrapping_add({})",
        "and": "({} & {})",
        "or": "({} | {})",
        "xor": "({} ^ {})",
        "mul": "{}.wrapping_mul({})",
    }
    VALUES: dict[str, str] = {"sub": "{}.wrapping_sub({})", "not": "(!{})", "count": "{}.count_ones()"}
    CONDITIONS: dict[str, str] = {"eq": "({} == {})", "ltu": "({} < {})"}
    CHANGES: dict[str, str] = {}  # effects that take values and answer nothing
    FLAGS: tuple[str, ...] = ()
    SCOPE: dict[str, str] = {}  # names that every row knows
    BORROWS = "?"  # a value whose text has this uses the processor, so that it needs a name before a change takes it

    def __init__(self, row: Row, rules: dict[str, tuple[list[str], S.Sexp]]) -> None:
        self.row, self.rules = row, rules
        self.scope: list[dict[str, str]] = [{**self.SCOPE, **{name: f"f_{name.lower()}" for name in row.diagram.fields}}]
        self.changed: str | None = None  # the first effect that a repeated instruction would feel
        self.lines: list[str] = []
        self.depth, self.fresh = 1, 0

    def out(self, text: str) -> None:
        self.lines.append("    " * self.depth + text)

    def named(self, name: str, value: str) -> str:
        """Give a value a Rust name of its own."""
        self.fresh += 1
        rust = f"{name.replace('-', '_')}_{self.fresh}"
        self.out(f"let {rust} = {value};")
        return rust

    def lookup(self, name: str) -> str:
        for names in reversed(self.scope):
            if name in names:
                if name in self.row.diagram.fields and names is self.scope[0]:
                    self.row.read.add(name)
                return names[name]
        raise Refused(f"{self.row.name}: nothing binds {name}")

    # ---- values --------------------------------------------------------------------------------------------------------------

    def special_value(self, op: str, args: list[S.Sexp], e: S.Sexp) -> str | None:
        """The text of a value that only this processor has."""
        return None

    def value(self, e: S.Sexp) -> str:
        where = self.row.name
        if isinstance(e, S.Symbol):
            return self.lookup(str(e))
        if isinstance(e, int):
            need(0 <= e < 1 << 32, f"{where}: {e} has more than 32 bits")
            return f"{e:#x}" if e > 255 else str(e)
        op, args = str(e[0]), e[1:]
        if op in self.FOLDED:
            text = self.grouped(args[0])
            for x in args[1:]:
                other = self.value(x)
                text = self.FOLDED[op].format(text, bare(other) if op in ("add", "mul") else other)
            return text
        if op in self.VALUES:
            values = [bare(self.value(x)) for x in args]
            if op in ("sub", "not", "count"):
                values[0] = self.grouped(args[0])
            return self.VALUES[op].format(*values)
        if op == "flag":
            need(args[0] in self.FLAGS, f"{where}: {e}")
            return f"u32::from(cpu.{args[0]})"
        if op == "bits":
            high, low, x = args
            need(isinstance(high, int) and isinstance(low, int) and 31 >= high >= low >= 0, f"{where}: {e}")
            text = f"({self.grouped(x)} >> {low})" if low else self.grouped(x)
            return text if high == 31 else f"({text} & {(1 << (high - low + 1)) - 1:#x})"
        if op == "sext":
            need(isinstance(args[0], int) and 0 < args[0] < 32, f"{where}: {e}")
            return f"arith::sext({args[0]}, {bare(self.value(args[1]))})"
        if op == "if":
            condition, yes, no = bare(self.truth(args[0])), bare(self.value(args[1])), bare(self.value(args[2]))
            return f"if {condition} {{ {yes} }} else {{ {no} }}"
        if op in self.CONDITIONS:
            return f"u32::from({bare(self.truth(e))})"
        text = self.special_value(op, args, e)
        need(text is not None, f"{where}: ({op} ...) is no value")
        return text

    def grouped(self, e: S.Sexp) -> str:
        """A value to which an operator or a method can be attached."""
        text = self.value(e)
        if isinstance(e, int):
            return f"{text}_u32"
        return f"({text})" if text.startswith("if ") else text

    def truth(self, e: S.Sexp) -> str:
        """A condition; a value is one if it is not 0."""
        op = str(e[0]) if isinstance(e, list) else ""
        if op in self.CONDITIONS:
            return self.CONDITIONS[op].format(*(self.value(x) for x in e[1:]))
        if op in ("and", "or") and all(isinstance(x, list) and str(x[0]) in (*self.CONDITIONS, "and", "or") for x in e[1:]):
            return "(" + (" && " if op == "and" else " || ").join(self.truth(x) for x in e[1:]) + ")"
        return f"{self.grouped(e)} != 0"

    # ---- effects ---------------------------------------------------------------------------------------------------------------

    def special_bind(self, name: str, e: S.Sexp) -> str | None:
        """The Rust name of a bound value that is no number."""
        return None

    def bind(self, name: S.Sexp, e: S.Sexp) -> None:
        need(isinstance(name, S.Symbol) and re.fullmatch(r"[a-z][a-z-]*", name) and name not in self.row.diagram.fields and name not in self.SCOPE,
             f"{self.row.name}: {name} cannot be bound")
        self.scope[-1][str(name)] = self.special_bind(name, e) or self.named(name, bare(self.value(e)))

    def let(self, e: S.Sexp) -> None:
        self.scope.append({})
        rest = e[1:]
        while rest and isinstance(rest[0], S.Symbol):
            need(len(rest) > 2, f"{self.row.name}: a `let` ends without an effect")
            self.bind(rest[0], rest[1])
            rest = rest[2:]
        self.effects(rest)
        self.scope.pop()

    def rule(self, e: S.Sexp) -> None:
        names, body = self.rules[str(e[0])]
        need(len(names) == len(e) - 1, f"{self.row.name}: ({e[0]}) takes {len(names)}")
        values = [self.value(x) for x in e[1:]]
        inner = {n: self.named(n, bare(v)) for n, v in zip(names, values)}
        kept, self.scope = self.scope, [{}, inner]
        self.effect(body)
        self.scope = kept

    def branches(self, condition: S.Sexp, yes: list[S.Sexp], no: list[S.Sexp]) -> None:
        self.out(f"if {bare(self.truth(condition))} {{")
        before, after = self.changed, None
        for i, side in enumerate((yes, no) if no else (yes,)):
            if i:
                self.out("} else {")
            self.changed = before
            self.depth += 1
            self.effects(side)
            self.depth -= 1
            after = after or self.changed
        self.changed = after
        self.out("}")

    def effects(self, forms: list[S.Sexp]) -> None:
        for form in forms:
            self.effect(form)

    def special_effect(self, op: str, args: list[S.Sexp], e: S.Sexp) -> bool:
        """Write an effect that only this processor has, and say whether it was one."""
        return False

    def effect(self, e: S.Sexp) -> None:
        where = self.row.name
        need(isinstance(e, list), f"{where}: {e} is no effect")
        op, args = str(e[0]), e[1:]
        if op == "nothing":
            return
        if op == "seq":
            return self.effects(args)
        if op == "let":
            return self.let(e)
        if op in self.rules:
            return self.rule(e)
        if op == "when":
            return self.branches(args[0], args[1:], [])
        if op == "if":
            return self.branches(args[0], [args[1]], [args[2]])
        if self.special_effect(op, args, e):
            return
        if op == "set-flag":
            need(args[0] in self.FLAGS, f"{where}: {e}")
            self.out(f"cpu.{args[0]} = {bare(self.truth(args[1]))};")
        elif op in self.CHANGES:
            values = [bare(self.value(x)) for x in args]
            self.out(self.CHANGES[op].format(*(self.named("read", v) if self.BORROWS in v else v for v in values)))
        else:
            raise Refused(f"{where}: ({op} ...) is no effect here")
        self.changed = op

    # ---- the function ------------------------------------------------------------------------------------------------------------

    def fields(self) -> list[str]:
        """The lines that take the fields out of the instruction, and the check that each field is used as the row says."""
        row = self.row
        for name in row.diagram.fields:
            need(name in row.read or name in row.ignored, f"{row.name}: field {name} is read by no rule")
            need(name not in row.read or name not in row.ignored, f"{row.name}: field {name} is read and called ignored")
        for name in row.ignored:
            need(name in row.diagram.fields, f"{row.name}: {name} is ignored and is no field")
        return [f"    let f_{name.lower()} = {row.extract(name)};" for name in row.diagram.fields if name in row.read]


PATTERN = """/// One encoding: an instruction is this one if its bits under `mask` are `value`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pattern {
    /// The row's name in the definition.
    pub name: &'static str,
    /// The manual's section.
    pub page: &'static str,
    /// How an assembler writes it.
    pub syntax: &'static str,
    /// The manual's diagram, from the highest bit down.
    pub diagram: &'static str,
    /// Whether it has two halfwords; the first one is then the upper half of `mask` and `value`.
    pub wide: bool,
    /// The bits that decide.
    pub mask: u32,
    /// What they must be.
    pub value: u32,
}
"""


def patterns(rows: list[Row]) -> list[str]:
    """The table of the encodings, in Rust."""
    return ["/// Every encoding, the narrower one first where two overlap.", f"pub const PATTERNS: [Pattern; {len(rows)}] = [",
            *(f'    Pattern {{ name: "{r.name}", page: "{r.page}", syntax: "{r.syntax}", diagram: "{r.encoding}", wide: {str(r.diagram.length == 32).lower()}, '
              f"mask: {r.diagram.mask:#010x}, value: {r.diagram.value:#010x} }}," for r in rows), "];", ""]


def formatted(text: str) -> str:
    done = subprocess.run(["rustfmt", "--edition", "2021", "--emit", "stdout"], input=text, capture_output=True, text=True, cwd=ROOT, check=False)
    need(done.returncode == 0, "rustfmt: " + done.stderr[:400])
    return done.stdout


def current(path: Path, made: str) -> bool:
    return path.is_file() and path.read_text(encoding="utf-8") == made


def census(definition: Definition, begins_long: Callable[[int], bool]) -> tuple[dict[str, int], int, int]:
    """Halfwords of each 16-bit row, halfwords that begin a 32-bit instruction, and halfwords that no row takes."""
    rows = [r for r in definition.rows if r.diagram.length == 16]
    count, long, none = {r.name: 0 for r in rows}, 0, 0
    for h in range(1 << 16):
        if begins_long(h):
            long += 1
            continue
        name = next((r.name for r in rows if h & r.diagram.mask == r.diagram.value), None)
        if name:
            count[name] += 1
        else:
            none += 1
    return count, long, none
