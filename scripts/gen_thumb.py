#!/usr/bin/env python3
"""The Armv6-M instruction table and its functions, from `definitions/arm/v6m.sexp` (`MCU-RP2040.1`).

The definition holds one row per encoding: the diagram of the manual, the rule, the cycles. `schema/instructions.sexp` declares its forms. This
script checks the rows against each other and writes `crates/semulith-armv6m/src/definition.rs`: the patterns, a name for each row, and one
function per row. There is no table to interpret while a program runs: a rule becomes plain code.

What is refused, besides what the schema refuses: a diagram that is not 16 or 32 bits long; two rows that share an encoding, unless the wider one
names the narrower one in `see`; a `see` that is not true; a name that nothing binds; a field that no rule reads, unless the row says
`(ignored ...)`; a register, flag or special register that changes before the row's last memory access, because an instruction that fails there
must be repeatable (Armv6-M, B1.5.9 and B1.5.10).

    python3 scripts/gen_thumb.py [--out FILE]            write the file
    python3 scripts/gen_thumb.py --check [--out FILE]    compare it with what is there (the DEF-GEN doctrine)
    python3 scripts/gen_thumb.py --census                how many halfwords each row takes
    python3 scripts/gen_thumb.py --self-test             a small definition, and each refusal by its reason
"""
from __future__ import annotations

import argparse
import re
import subprocess
import sys
import tempfile
from dataclasses import dataclass, field
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_sexp_schema as Schema  # noqa: E402
import sexp as S  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
SCHEMA = ROOT / "schema" / "instructions.sexp"
SOURCE = ROOT / "definitions" / "arm" / "v6m.sexp"
OUT = ROOT / "crates" / "semulith-armv6m" / "src" / "definition.rs"


class Refused(Exception):
    """The definition is not one that a processor can be made of."""


# The Rust text of a value. Those in FOLDED take two or more operands and are folded from the left.
FOLDED = {
    "add": "{}.wrapping_add({})",
    "and": "({} & {})",
    "or": "({} | {})",
    "xor": "({} ^ {})",
    "mul": "{}.wrapping_mul({})",
}
VALUES = {
    "sub": "{}.wrapping_sub({})",
    "not": "(!{})",
    "count": "{}.count_ones()",
    "carry": "arith::carry({}, {}, {})",
    "overflow": "arith::overflow({}, {}, {})",
    "lsl": "arith::lsl({}, {})",
    "lsr": "arith::lsr({}, {})",
    "asr": "arith::asr({}, {})",
    "ror": "arith::ror({}, {})",
    "lsl-carry": "arith::lsl_carry({}, {}, cpu.c)",
    "lsr-carry": "arith::lsr_carry({}, {}, cpu.c)",
    "asr-carry": "arith::asr_carry({}, {}, cpu.c)",
    "ror-carry": "arith::ror_carry({}, {}, cpu.c)",
    "r": "cpu.r({})",
    "special": "cpu.special({})",
    "multiplier": "cpu.options.multiplier",
}
CONDITIONS = {
    "eq": "({} == {})",
    "ltu": "({} < {})",
    "not-special": "!special::exists({})",
    "condition": "cpu.condition({})",
}
# Effects that take values and answer nothing.
CHANGES = {
    "set": "cpu.set_r({}, {});",
    "set-special": "cpu.set_special({}, {});",
    "mask-interrupts": "cpu.mask_interrupts({});",
    "branch": "cpu.branch({});",
    "branch-link-exchange": "cpu.branch_link_exchange({});",
    "send-event": "cpu.send_event();",
    "wait-for-event": "cpu.wait_for_event();",
    "wait-for-interrupt": "cpu.wait_for_interrupt();",
}
# Effects that end the instruction with an exception; they stand alone.
ENDS = {
    "undefined": "Err(Stop::Undefined)",
    "supervisor-call": "Err(Stop::SupervisorCall)",
    "breakpoint": "Err(Stop::Breakpoint({}))",
}
FLAGS = ("n", "z", "c", "v")
WIDTHS = (1, 2, 4)
KEYWORDS = ("yield",)  # names of instructions that Rust keeps for itself
LONG = (0b11101, 0b11110, 0b11111)  # bits 15 to 11 of a halfword that begins a 32-bit instruction (A5.1)


@dataclass
class Row:
    name: str
    page: str
    syntax: str
    encoding: str
    length: int  # 16 or 32
    mask: int  # the bits that decide
    value: int
    should_mask: int  # the manual's (0) and (1)
    should_value: int
    fields: dict[str, tuple[int, int]]  # name -> (lowest bit, width)
    see: tuple[str, ...]
    ignored: tuple[str, ...]
    unpredictable: S.Sexp | None
    cycles: S.Sexp
    effect: S.Sexp
    read: set[str] = field(default_factory=set)

    @property
    def rust(self) -> str:
        return self.name.replace("-", "_") + ("_" if self.name in KEYWORDS else "")


@dataclass
class Definition:
    rows: list[Row]
    rules: dict[str, tuple[list[str], S.Sexp]]  # name -> what it takes, and its effect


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

def diagram(text: str, where: str) -> tuple[int, int, int, int, int, dict[str, tuple[int, int]]]:
    """Length, mask, value, the "should be" mask and value, and the fields of one encoding diagram."""
    halves = text.split("/")
    need(len(halves) in (1, 2), f"{where}: an instruction has one or two halfwords")
    total = 16 * len(halves)
    bits: list[tuple[str, int]] = []  # kind and bit, from the top
    fields: dict[str, tuple[int, int]] = {}
    for half in halves:
        before = len(bits)
        for part in re.findall(r"\([01]\)|[01]+|[A-Za-z][A-Za-z0-9]*:\d+|\S", half):
            if re.fullmatch(r"\([01]\)", part):
                bits.append(("should", int(part[1])))
            elif re.fullmatch(r"[01]+", part):
                bits.extend(("fixed", int(b)) for b in part)
            else:
                m = re.fullmatch(r"([A-Za-z][A-Za-z0-9]*):(\d+)", part)
                need(m is not None, f"{where}: {part!r} is no part of a diagram")
                name, width = m[1], int(m[2])
                need(name not in fields, f"{where}: field {name} twice")
                bits.extend(("field", 0) for _ in range(width))
                fields[name] = (total - len(bits), width)
        need(len(bits) - before == 16, f"{where}: a halfword of {len(bits) - before} bits")
    places = [(kind, bit, total - 1 - i) for i, (kind, bit) in enumerate(bits)]
    mask, should = (sum(1 << at for kind, _, at in places if kind == k) for k in ("fixed", "should"))
    value, should_value = (sum(bit << at for kind, bit, at in places if kind == k) for k in ("fixed", "should"))
    top = total - 5
    long = mask >> top & 0x1F == 0x1F and value >> top & 0x1F in LONG
    need((total == 32) == long, f"{where}: bits 15 to 11 decide the length (A5.1), and they say another one")
    return total, mask, value, should, should_value, fields


def every(form: S.Sexp, name: str) -> tuple[str, ...]:
    return tuple(str(child[1]) for child in S.children(form, name))


def first(form: S.Sexp, name: str) -> S.Sexp | None:
    found = S.children(form, name)
    return found[0][1] if found else None


def row(form: S.Sexp) -> Row:
    name = str(first(form, "name"))
    cycles = [c for c in (first(form, "cycles"), first(form, "cycles-by")) if c is not None]
    need(len(cycles) == 1, f"{name}: a row has (cycles ...) or (cycles-by ...)")
    return Row(name, first(form, "page"), first(form, "syntax"), first(form, "encoding"), *diagram(first(form, "encoding"), name), every(form, "see"),
               every(form, "ignored"), first(form, "unpredictable"), cycles[0], first(form, "effect"))


def load(text: str, where: str) -> Definition:
    faults = Schema.validate_text(text, *Schema.load_schema(SCHEMA), where)
    need(not faults, "; ".join(faults[:3]))
    forms = S.parse(text, where)
    need(len(forms) == 1 and S.head(forms[0]) == "instructions", f"{where}: one (instructions ...)")
    rules = {str(first(f, "name")): (list(every(f, "takes")), first(f, "effect")) for f in S.children(forms[0], "rule")}
    need(len(rules) == len(S.children(forms[0], "rule")), "two rules have one name")
    rows = [row(form) for form in S.children(forms[0], "instruction")]
    names = [r.name for r in rows]
    need(len(set(names)) == len(names), "two rows have one name")
    for r in rows:
        for other in r.see:
            need(other in names, f"{r.name}: see {other}, which is no row")
    disjoint(rows)
    # The narrower row first: the decoder takes the first one that fits.
    return Definition(sorted(rows, key=lambda r: (-r.length, -bin(r.mask).count("1"), r.name)), rules)


def disjoint(rows: list[Row]) -> None:
    """Two rows share an encoding only if the wider one names the narrower one."""
    for i, a in enumerate(rows):
        for b in rows[i + 1:]:
            if a.length != b.length:
                continue
            shared = (a.value ^ b.value) & a.mask & b.mask == 0
            for wide, narrow in ((a, b), (b, a)):
                need(narrow.name not in wide.see or shared, f"{wide.name}: see {narrow.name}, and they share no encoding")
            need(not shared or (b.name in a.see) != (a.name in b.see),
                 f"{a.name} and {b.name} share an encoding, and not exactly one names the other")


# ---------------------------------------------------------------------------- one row's function

class Code:
    """The lines of one row's function."""

    def __init__(self, row: Row, rules: dict[str, tuple[list[str], S.Sexp]]) -> None:
        self.row, self.rules = row, rules
        self.scope: list[dict[str, str]] = [{"pc": "cpu.pc.wrapping_add(4)", **{name: f"f_{name.lower()}" for name in row.fields}}]
        self.lists: set[str] = set()  # the Rust names that hold the words of a `load-list`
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

    def access(self) -> None:
        need(self.changed is None, f"{self.row.name}: a memory access after `{self.changed}`: an instruction that fails could not be repeated")

    def width(self, form: S.Sexp, bytes_: S.Sexp) -> S.Sexp:
        need(bytes_ in WIDTHS, f"{self.row.name}: {form}: an access has 1, 2 or 4 bytes")
        return bytes_

    def lookup(self, name: str) -> str:
        for names in reversed(self.scope):
            if name in names:
                if name in self.row.fields and names is self.scope[0]:
                    self.row.read.add(name)
                return names[name]
        raise Refused(f"{self.row.name}: nothing binds {name}")

    # ---- values --------------------------------------------------------------------------------------------------------------

    def value(self, e: S.Sexp) -> str:
        where = self.row.name
        if isinstance(e, S.Symbol):
            return self.lookup(str(e))
        if isinstance(e, int):
            need(0 <= e < 1 << 32, f"{where}: {e} has more than 32 bits")
            return f"{e:#x}" if e > 255 else str(e)
        op, args = str(e[0]), e[1:]
        if op in FOLDED:
            text = self.grouped(args[0])
            for x in args[1:]:
                other = self.value(x)
                text = FOLDED[op].format(text, bare(other) if op in ("add", "mul") else other)
            return text
        if op in VALUES:
            values = [bare(self.value(x)) for x in args]
            if op in ("sub", "not", "count"):
                values[0] = self.grouped(args[0])
            return VALUES[op].format(*values)
        if op == "flag":
            need(args[0] in FLAGS, f"{where}: {e}")
            return f"u32::from(cpu.{args[0]})"
        if op == "bits":
            high, low, x = args
            need(isinstance(high, int) and isinstance(low, int) and 31 >= high >= low >= 0, f"{where}: {e}")
            text = f"({self.grouped(x)} >> {low})" if low else self.grouped(x)
            return text if high == 31 else f"({text} & {(1 << (high - low + 1)) - 1:#x})"
        if op == "sext":
            need(isinstance(args[0], int) and 0 < args[0] < 32, f"{where}: {e}")
            return f"arith::sext({args[0]}, {bare(self.value(args[1]))})"
        if op == "concat":
            return self.concat(e)
        if op == "if":
            condition, yes, no = bare(self.truth(args[0])), bare(self.value(args[1])), bare(self.value(args[2]))
            return f"if {condition} {{ {yes} }} else {{ {no} }}"
        if op == "load":
            self.access()
            return f"cpu.load(env, {self.width(e, args[0])}, {bare(self.value(args[1]))})?"
        if op in CONDITIONS:
            return f"u32::from({bare(self.truth(e))})"
        raise Refused(f"{where}: ({op} ...) is no value")

    def concat(self, e: S.Sexp) -> str:
        text, room = "", 0
        for x in e[1:]:
            width = 1 if isinstance(x, list) and str(x[0]) in CONDITIONS else self.row.fields.get(str(x), (0, 0))[1]
            need(width > 0, f"{self.row.name}: the width of {x} is not known")
            room += width
            value = self.value(x)
            text = f"(({text} << {width}) | {value})" if text else value
        need(room <= 32, f"{self.row.name}: {e}")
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
        if op in CONDITIONS:
            return CONDITIONS[op].format(*(self.value(x) for x in e[1:]))
        if op in ("and", "or") and all(isinstance(x, list) and str(x[0]) in (*CONDITIONS, "and", "or") for x in e[1:]):
            return "(" + (" && " if op == "and" else " || ").join(self.truth(x) for x in e[1:]) + ")"
        return f"{self.grouped(e)} != 0"

    # ---- effects ---------------------------------------------------------------------------------------------------------------

    def bind(self, name: S.Sexp, e: S.Sexp) -> None:
        need(isinstance(name, S.Symbol) and re.fullmatch(r"[a-z][a-z-]*", name) and name not in self.row.fields and name != "pc",
             f"{self.row.name}: {name} cannot be bound")
        if isinstance(e, list) and str(e[0]) == "load-list":
            self.access()
            rust = self.named(name, f"cpu.load_list(env, {bare(self.value(e[1]))}, {bare(self.value(e[2]))})?")
            self.lists.add(rust)
        else:
            rust = self.named(name, bare(self.value(e)))
        self.scope[-1][str(name)] = rust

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
        if op == "store":
            self.access()
            return self.out(f"cpu.store(env, {self.width(e, args[0])}, {bare(self.value(args[1]))}, {bare(self.value(args[2]))})?;")
        if op == "store-list":
            self.access()
            return self.out(f"cpu.store_list(env, {bare(self.value(args[0]))}, {bare(self.value(args[1]))})?;")
        if op == "set-list":
            values = self.value(args[1])
            need(values in self.lists, f"{where}: {args[1]} is no list")
            self.out(f"cpu.set_list({self.value(args[0])}, &{values});")
        elif op == "set-flag":
            need(args[0] in FLAGS, f"{where}: {e}")
            self.out(f"cpu.{args[0]} = {bare(self.truth(args[1]))};")
        elif op == "branch-exchange":
            self.out(f"cpu.branch_exchange(env, {self.value(args[0])})?;")
        elif op in CHANGES:
            values = [bare(self.value(x)) for x in args]
            # An access borrows the processor, so that its answer needs a name.
            self.out(CHANGES[op].format(*(self.named("read", v) if "?" in v else v for v in values)))
        else:
            raise Refused(f"{where}: ({op} ...) is no effect here")
        self.changed = op


def function(row: Row, rules: dict[str, tuple[list[str], S.Sexp]]) -> str:
    code = Code(row, rules)
    end, effect = "Ok(())", row.effect
    if str(effect[0]) in ENDS:
        end, effect = ENDS[str(effect[0])].format(*(code.value(x) for x in effect[1:])), [S.Symbol("nothing")]
    refusals = [f"op & {row.should_mask:#x} != {row.should_value:#x}"] if row.should_mask else []
    refusals += [bare(code.truth(row.unpredictable))] if row.unpredictable is not None else []
    for condition in refusals:
        code.out(f"if {condition} {{")
        code.out("    return Err(Stop::Unpredictable);")
        code.out("}")
    if (cycles := bare(code.value(row.cycles))) != "1":  # which every step begins with
        code.out(f"cpu.cost = {cycles};")
    code.effect(effect)
    code.out(end)
    for name in row.fields:
        need(name in row.read or name in row.ignored, f"{row.name}: field {name} is read by no rule")
        need(name not in row.read or name not in row.ignored, f"{row.name}: field {name} is read and called ignored")
    for name in row.ignored:
        need(name in row.fields, f"{row.name}: {name} is ignored and is no field")
    head = [f"    let f_{name.lower()} = " + (f"(op >> {low})" if low else "op") + f" & {(1 << width) - 1:#x};"
            for name, (low, width) in row.fields.items() if name in row.read]
    body = "\n".join([*head, *code.lines])
    cpu, env, op = (name if re.search(rf"\b{name}\b", body) else "_" + name for name in ("cpu", "env", "op"))
    return "\n".join([
        f"/// `{row.syntax}`, {row.page}.",
        "#[inline]",
        f"fn {row.rust}<E: Environment>({cpu}: &mut Processor, {env}: &mut E, {op}: u32) -> Result<(), Stop> {{",
        body,
        "}",
        "",
    ])


HEAD = """//! The Armv6-M instructions: patterns, names, and one function for each encoding.
//!
//! Generated by `scripts/gen_thumb.py` from `definitions/arm/v6m.sexp`. Do not edit by hand.

use crate::arith;
use crate::processor::{Processor, Stop};
use crate::special;
use semulith_core::env::Environment;

/// One encoding: an instruction is this one if its bits under `mask` are `value`.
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
EXECUTE = """/// Run the instruction `op`, whose row in [`PATTERNS`] is `row`.
///
/// # Errors
/// Why the instruction did not end as an ordinary one.
#[inline]
pub fn execute<E: Environment>(cpu: &mut Processor, env: &mut E, row: u8, op: u32) -> Result<(), Stop> {
    match row {"""


def generate(definition: Definition) -> str:
    rows = definition.rows
    functions = [function(r, definition.rules) for r in rows]
    patterns = [f'    Pattern {{ name: "{r.name}", page: "{r.page}", syntax: "{r.syntax}", diagram: "{r.encoding}", wide: {str(r.length == 32).lower()}, '
                f"mask: {r.mask:#010x}, value: {r.value:#010x} }}," for r in rows]
    return "\n".join([
        HEAD,
        "/// Every encoding, the narrower one first where two overlap.",
        f"pub const PATTERNS: [Pattern; {len(rows)}] = [",
        *patterns,
        "];",
        "",
        *functions,
        EXECUTE,
        *(f"        {i} => {r.rust}(cpu, env, op)," for i, r in enumerate(rows)),
        "        _ => Err(Stop::Undefined),",
        "    }",
        "}",
        "",
    ])


def formatted(text: str) -> str:
    done = subprocess.run(["rustfmt", "--edition", "2021", "--emit", "stdout"], input=text, capture_output=True, text=True, cwd=ROOT, check=False)
    need(done.returncode == 0, "rustfmt: " + done.stderr[:400])
    return done.stdout


def current(path: Path, made: str) -> bool:
    return path.is_file() and path.read_text(encoding="utf-8") == made


# ---------------------------------------------------------------------------- questions

def census(definition: Definition) -> tuple[dict[str, int], int, int]:
    """Halfwords of each 16-bit row, halfwords that begin a 32-bit instruction, and halfwords that no row takes."""
    rows = [r for r in definition.rows if r.length == 16]
    count, long, none = {r.name: 0 for r in rows}, 0, 0
    for h in range(1 << 16):
        if h >> 11 in LONG:
            long += 1
            continue
        name = next((r.name for r in rows if h & r.mask == r.value), None)
        if name:
            count[name] += 1
        else:
            none += 1
    return count, long, none


SAMPLE = """(instructions (id "sample") (source MANUAL) (cycles-source MANUAL)
  (rule (name set-nz) (takes result) (effect (seq (set-flag n (bits 31 31 result)) (set-flag z (eq result 0)))))
  (instruction (name shift) (page "A1.1.1") (encoding "00000 imm5:5 Rm:3 Rd:3") (syntax "SHIFT") (cycles 1) (see copy)
    (effect (let result (lsl (r Rm) imm5) (set Rd result) (set-nz result))))
  (instruction (name copy) (page "A1.1.2") (encoding "0000000000 Rm:3 Rd:3") (syntax "COPY") (cycles 1) (effect (set Rd (r Rm))))
  (instruction (name put) (page "A1.1.3") (encoding "11000 Rn:3 list:8") (syntax "PUT") (cycles-by (add 1 (count list)))
    (unpredictable (eq list 0))
    (effect (let low (r Rn) (store-list list low) (set Rn (add low (mul 4 (count list)))))))
  (instruction (name jump) (page "A1.1.4") (encoding "11110 imm11:11 / (1)(1)(1)(1) imm12:12") (syntax "JUMP") (cycles 3) (ignored imm12)
    (effect (branch (add pc imm11)))))
"""
REFUSALS = (
    ("two rows that share an encoding", " (see copy)", "", "share an encoding"),
    ("a `see` that is not true", "(see copy)", "(see copy) (see put)", "share no encoding"),
    ("a `see` that names no row", "(see copy)", "(see copies)", "which is no row"),
    ("two rows with one name", "(name put)", "(name copy)", "two rows have one name"),
    ("a diagram one bit short", '"11000 Rn:3 list:8"', '"1100 Rn:3 list:8"', "a halfword of 15 bits"),
    ("a diagram with a sign that is none", '"11000 Rn:3 list:8"', '"11000 Rn list:8"', "no part of a diagram"),
    ("a 32-bit diagram with a 16-bit beginning", '"11110 imm11:11', '"11100 imm11:11', "decide the length"),
    ("a field that no rule reads", "(add pc imm11)", "(add pc 2)", "imm11 is read by no rule"),
    ("a field that is read and called ignored", "(add pc imm11)", "(add pc imm11 imm12)", "read and called ignored"),
    ("an ignored field that is none", "(ignored imm12)", "(ignored imm12) (ignored imm13)", "is no field"),
    ("a name that nothing binds", "(lsl (r Rm) imm5)", "(lsl (r Rm) imm6)", "nothing binds imm6"),
    ("a name that is a field already", "(let low (r Rn)", "(let Rn (r Rn)", "cannot be bound"),
    ("a `let` without an effect", "(let low (r Rn) (store-list list low) (set Rn (add low (mul 4 (count list)))))", "(let low (r Rn) list)",
     "ends without an effect"),
    ("a register that changes before a memory access", "(store-list list low) (set Rn (add low (mul 4 (count list))))",
     "(set Rn (add low (mul 4 (count list)))) (store-list list low)", "could not be repeated"),
    ("a time given twice", "(cycles 3)", "(cycles 3) (cycles-by (multiplier))", "(cycles ...) or (cycles-by ...)"),
    ("an effect as a value", "(set Rd (r Rm))", "(set Rd (branch Rm))", "is no value"),
    ("a value as an effect", "(set Rd result) (set-nz result)", "(set Rd result) (add result 1)", "is no effect"),
    ("a rule that takes another number", "(takes result)", "(takes result) (takes more)", "(set-nz) takes 2"),
    ("an operator that does not exist", "(set Rd (r Rm))", "(set Rd (rr Rm))", "rr"),
    ("an operator with too few operands", "(set Rd (r Rm))", "(set Rd)", "set"),
    ("a section that is none", '"A1.1.4"', '"C1.1.4"', "page"),
)


def self_test() -> int:
    passed = failed = 0

    def arm(what: str, good: bool, said: str = "") -> None:
        nonlocal passed, failed
        passed, failed = passed + good, failed + (not good)
        print(f"{'PASS' if good else 'FAIL'}   {what}" + ("" if good else f": {said}"))

    sample = load(SAMPLE, "sample")
    text = formatted(generate(sample))
    arm("the narrower row stands before the wider one", [r.name for r in sample.rows] == ["jump", "copy", "put", "shift"], str([r.name for r in sample.rows]))
    arm("a row becomes a function with its refusal, its time and its effect", all(line in text for line in (
        "if f_list == 0 {", "cpu.cost = 1_u32.wrapping_add(f_list.count_ones());", "cpu.store_list(env, f_list, low_1)?;")), text)
    arm("the bits that should be 1 are asked for", "if op & 0xf000 != 0xf000 {" in text, text)
    with tempfile.TemporaryDirectory() as scratch:
        module = Path(scratch) / "definition.rs"
        arm("a module that is not there is not current", not current(module, text), "current")
        module.write_text(text, encoding="utf-8")
        arm("a module as it was written is current", current(module, text), "not current")
        module.write_text(text.replace("cpu.cost = 3;", "cpu.cost = 4;"), encoding="utf-8")
        arm("a module that was edited by hand is not", not current(module, text), "current")
    count, long, none = census(sample)
    arm("every halfword is counted once", (count, long, none) == ({"copy": 64, "put": 2048, "shift": 1984}, 6144, 55296), str((count, long, none)))
    for what, old, new, reason in REFUSALS:
        need(SAMPLE.count(old) == 1, f"self-test: {old!r} stands {SAMPLE.count(old)} times")
        try:
            generate(load(SAMPLE.replace(old, new), "sample"))
            arm(f"refuses {what}", False, "accepted")
        except Refused as error:
            arm(f"refuses {what}", reason in str(error), str(error))
    print(f"GEN-THUMB --self-test: {passed} pass / {failed} fail")
    return 1 if failed else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--out", type=Path, default=OUT)
    what = parser.add_mutually_exclusive_group()
    for name in ("--check", "--census", "--self-test"):
        what.add_argument(name, action="store_true")
    args = parser.parse_args()
    try:
        if args.self_test:
            return self_test()
        definition = load(SOURCE.read_text(encoding="utf-8"), str(SOURCE.relative_to(ROOT)))
        if args.census:
            count, long, none = census(definition)
            for name, n in count.items():
                print(f"{n:6} {name}")
            print(f"{long:6} first halfword of a 32-bit instruction\n{none:6} undefined")
            return 0
        made = formatted(generate(definition))
        same = current(args.out, made)
        if args.check:
            print(f"gen_thumb: {args.out} " + ("is what the definition gives" if same else "is NOT what the definition gives: `make sources`"))
            return 0 if same else 1
        if not same:
            args.out.write_text(made, encoding="utf-8")
        print(f"gen_thumb: wrote {args.out}, {len(definition.rows)} encodings")
        return 0
    except (Refused, S.SexpError, Schema.SchemaError, OSError) as error:
        print(f"gen_thumb: REFUSED: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
