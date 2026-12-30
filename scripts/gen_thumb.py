#!/usr/bin/env python3
"""The Armv6-M instruction table and its functions, from `definitions/arm/v6m.sexp` (`MCU-RP2040.1`).

The definition holds one row per encoding: the diagram of the manual, the rule, the cycles. `schema/instructions.sexp` declares its forms. This
script checks the rows against each other and writes `crates/semulith-armv6m/src/definition.rs`: the patterns, a name for each row, and one
function per row. There is no table to interpret while a program runs: a rule becomes plain code.

What is refused, besides what the schema and `scripts/instruction_rows.py` refuse: a diagram that is not 16 or 32 bits long; a register, flag or
special register that changes before the row's last memory access, because an instruction that fails there must be repeatable (Armv6-M, B1.5.9 and
B1.5.10).

    python3 scripts/gen_thumb.py [--out FILE]            write the file
    python3 scripts/gen_thumb.py --check [--out FILE]    compare it with what is there (the DEF-GEN doctrine)
    python3 scripts/gen_thumb.py --census                how many halfwords each row takes
    python3 scripts/gen_thumb.py --self-test             a small definition, and each refusal by its reason
"""
from __future__ import annotations

import argparse
import re
import sys
import tempfile
from collections.abc import Callable
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_sexp_schema as Schema  # noqa: E402
import instruction_rows as Rows  # noqa: E402
import sexp as S  # noqa: E402
from instruction_rows import Definition, Diagram, Refused, Row, bare, current, first, formatted, need  # noqa: E402

ROOT = Rows.ROOT
SCHEMA = ROOT / "schema" / "instructions.sexp"
SOURCE = ROOT / "definitions" / "arm" / "v6m.sexp"
OUT = ROOT / "crates" / "semulith-armv6m" / "src" / "definition.rs"
# Effects that end the instruction with an exception; they stand alone.
ENDS = {
    "undefined": "Err(Stop::Undefined)",
    "supervisor-call": "Err(Stop::SupervisorCall)",
    "breakpoint": "Err(Stop::Breakpoint({}))",
}
WIDTHS = (1, 2, 4)
LONG = (0b11101, 0b11110, 0b11111)  # bits 15 to 11 of a halfword that begins a 32-bit instruction (A5.1)


# ---------------------------------------------------------------------------- the definition

def diagram(text: str, where: str) -> Diagram:
    """The manual's diagram: `Rm:3` is a field of three bits, `(0)` a bit that should be 0."""
    halves = text.split("/")
    need(len(halves) in (1, 2), f"{where}: an instruction has one or two halfwords")
    total = 16 * len(halves)
    bits: list[tuple[str, int]] = []  # kind and bit, from the top
    fields: dict[str, list[tuple[int, int]]] = {}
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
                fields[name] = [(total - len(bits), width)]
        need(len(bits) - before == 16, f"{where}: a halfword of {len(bits) - before} bits")
    places = [(kind, bit, total - 1 - i) for i, (kind, bit) in enumerate(bits)]
    mask, should = (sum(1 << at for kind, _, at in places if kind == k) for k in ("fixed", "should"))
    value, should_value = (sum(bit << at for kind, bit, at in places if kind == k) for k in ("fixed", "should"))
    top = total - 5
    long = mask >> top & 0x1F == 0x1F and value >> top & 0x1F in LONG
    need((total == 32) == long, f"{where}: bits 15 to 11 decide the length (A5.1), and they say another one")
    return Diagram(total, mask, value, should, should_value, fields)


def load(text: str, where: str) -> Definition:
    return Rows.load(text, where, SCHEMA, diagram)


# ---------------------------------------------------------------------------- one row's function

class Code(Rows.Code):
    """The lines of one row's function, with what only Armv6-M has."""

    VALUES = {
        **Rows.Code.VALUES,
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
    CONDITIONS = {**Rows.Code.CONDITIONS, "not-special": "!special::exists({})", "condition": "cpu.condition({})"}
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
    ENDS = ENDS
    FLAGS = ("n", "z", "c", "v")
    SCOPE = {"pc": "cpu.pc.wrapping_add(4)"}

    def __init__(self, row: Row, rules: dict[str, tuple[list[str], S.Sexp]]) -> None:
        super().__init__(row, rules)
        self.lists: set[str] = set()  # the Rust names that hold the words of a `load-list`

    def refusals(self) -> list[tuple[str, str]]:
        """What is asked before the instruction does anything: a condition, and how the instruction ends if it holds."""
        unpredictable, should = first(self.row.form, "unpredictable"), (self.row.diagram.should_mask, self.row.diagram.should_value)
        conditions = [f"op & {should[0]:#x} != {should[1]:#x}"] if should[0] else []
        conditions += [bare(self.truth(unpredictable))] if unpredictable is not None else []
        return [(condition, "Unpredictable") for condition in conditions]

    def permission(self) -> list[str]:
        """Lines before those questions, and the lines before the effect."""
        return []

    def preparation(self) -> list[str]:
        return []

    def access(self) -> None:
        need(self.changed is None, f"{self.row.name}: a memory access after `{self.changed}`: an instruction that fails could not be repeated")

    def width(self, form: S.Sexp, bytes_: S.Sexp) -> S.Sexp:
        need(bytes_ in WIDTHS, f"{self.row.name}: {form}: an access has 1, 2 or 4 bytes")
        return bytes_

    def special_value(self, op: str, args: list[S.Sexp], e: S.Sexp) -> str | None:
        if op == "concat":
            return self.concat(e)
        if op == "load":
            self.access()
            return f"cpu.load(env, {self.width(e, args[0])}, {bare(self.value(args[1]))})?"
        return None

    def concat(self, e: S.Sexp) -> str:
        text, room = "", 0
        for x in e[1:]:
            width = 1 if isinstance(x, list) and str(x[0]) in self.CONDITIONS else self.row.width(str(x))
            need(width > 0, f"{self.row.name}: the width of {x} is not known")
            room += width
            value = self.value(x)
            text = f"(({text} << {width}) | {value})" if text else value
        need(room <= 32, f"{self.row.name}: {e}")
        return text

    def special_bind(self, name: str, e: S.Sexp) -> str | None:
        if not (isinstance(e, list) and str(e[0]) == "load-list"):
            return None
        self.access()
        rust = self.named(name, f"cpu.load_list(env, {bare(self.value(e[1]))}, {bare(self.value(e[2]))})?")
        self.lists.add(rust)
        return rust

    def special_effect(self, op: str, args: list[S.Sexp], e: S.Sexp) -> bool:
        if op == "store":
            self.access()
            self.out(f"cpu.store(env, {self.width(e, args[0])}, {bare(self.value(args[1]))}, {bare(self.value(args[2]))})?;")
        elif op == "store-list":
            self.access()
            self.out(f"cpu.store_list(env, {bare(self.value(args[0]))}, {bare(self.value(args[1]))})?;")
        elif op == "set-list":
            values = self.value(args[1])
            need(values in self.lists, f"{self.row.name}: {args[1]} is no list")
            self.out(f"cpu.set_list({self.value(args[0])}, &{values});")
            self.changed = op
        elif op == "branch-exchange":
            self.out(f"cpu.branch_exchange(env, {self.value(args[0])})?;")
            self.changed = op
        else:
            return False
        return True


def function(row: Row, rules: dict[str, tuple[list[str], S.Sexp]], language: type[Code] = Code) -> str:
    code = language(row, rules)
    end, effect = "Ok(())", row.effect
    if str(effect[0]) in code.ENDS:
        end, effect = code.ENDS[str(effect[0])].format(*(code.value(x) for x in effect[1:])), [S.Symbol("nothing")]
    for line in code.permission():
        code.out(line)
    for condition, stop in code.refusals():
        code.out(f"if {condition} {{")
        code.out(f"    return Err(Stop::{stop});")
        code.out("}")
    if (cycles := bare(code.value(row.cycles))) != "1":  # which every step begins with
        code.out(f"cpu.cost = {cycles};")
    for line in code.preparation():
        code.out(line)
    code.effect(effect)
    code.out(end)
    body = "\n".join([*code.fields(), *code.lines])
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

"""
EXECUTE = """/// Run the instruction `op`, whose row in [`PATTERNS`] is `row`.
///
/// # Errors
/// Why the instruction did not end as an ordinary one.
#[inline]
pub fn execute<E: Environment>(cpu: &mut Processor, env: &mut E, row: u8, op: u32) -> Result<(), Stop> {
    match row {"""


def generate(definition: Definition, head: str = HEAD, language: type[Code] = Code) -> str:
    rows = definition.rows
    functions = [function(r, definition.rules, language) for r in rows]
    return "\n".join([
        head + Rows.PATTERN,
        *Rows.patterns(rows),
        *functions,
        EXECUTE,
        *(f"        {i} => {r.rust}(cpu, env, op)," for i, r in enumerate(rows)),
        "        _ => Err(Stop::Undefined),",
        "    }",
        "}",
        "",
    ])


# ---------------------------------------------------------------------------- questions

def census(definition: Definition) -> tuple[dict[str, int], int, int]:
    return Rows.census(definition, lambda halfword: halfword >> 11 in LONG)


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


def main(name: str = "gen_thumb", about: str = __doc__, source: Path = SOURCE, out: Path = OUT, load: Callable[[str, str], Definition] = load,
         generate: Callable[[Definition], str] = generate, self_test: Callable[[], int] = self_test) -> int:
    """The command; `scripts/gen_thumb2.py` gives its own names and functions."""
    parser = argparse.ArgumentParser(description=about.split("\n")[0])
    parser.add_argument("--out", type=Path, default=out)
    what = parser.add_mutually_exclusive_group()
    for option in ("--check", "--census", "--self-test"):
        what.add_argument(option, action="store_true")
    args = parser.parse_args()
    try:
        if args.self_test:
            return self_test()
        definition = load(Rows.read(source), str(source.relative_to(ROOT)))
        if args.census:
            count, long, none = census(definition)
            for row, n in count.items():
                print(f"{n:6} {row}")
            print(f"{long:6} first halfword of a 32-bit instruction\n{none:6} undefined")
            return 0
        made = formatted(generate(definition))
        same = current(args.out, made)
        if args.check:
            print(f"{name}: {args.out} " + ("is what the definition gives" if same else "is NOT what the definition gives: `make sources`"))
            return 0 if same else 1
        if not same:
            args.out.write_text(made, encoding="utf-8")
        print(f"{name}: wrote {args.out}, {len(definition.rows)} encodings")
        return 0
    except (Refused, S.SexpError, Schema.SchemaError, OSError) as error:
        print(f"{name}: REFUSED: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
