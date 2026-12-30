#!/usr/bin/env python3
"""The AVR instruction table and its functions, from `definitions/avr/avre-plus.sexp` (`MCU-AVR.1`).

The definition holds one row per encoding: the opcode as the manual prints it, the rule, the cycles, and the other names that the manual gives to a
row. `schema/instructions-avr.sexp` declares its forms, and `scripts/instruction_rows.py` holds what this script shares with the one for Armv6-M. It
writes `crates/semulith-avr/src/definition.rs`: the patterns, the aliases, and one function per row.

What is refused, besides what the schema and the shared part refuse: an opcode that is not 16 or 32 bits long; a flag that the status register does
not have; an alias for a name that no row has, or with a name that a row has.

    python3 scripts/gen_avr.py [--out FILE]            write the file
    python3 scripts/gen_avr.py --check [--out FILE]    compare it with what is there (the DEF-GEN doctrine)
    python3 scripts/gen_avr.py --census                how many words each row takes
    python3 scripts/gen_avr.py --self-test             a small definition, and each refusal by its reason
"""
from __future__ import annotations

import argparse
import itertools
import re
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_sexp_schema as Schema  # noqa: E402
import instruction_rows as Rows  # noqa: E402
import sexp as S  # noqa: E402
from instruction_rows import Definition, Diagram, Refused, Row, bare, current, first, formatted, need  # noqa: E402

ROOT = Rows.ROOT
SCHEMA = ROOT / "schema" / "instructions-avr.sexp"
SOURCE = ROOT / "definitions" / "avr" / "avre-plus.sexp"
OUT = ROOT / "crates" / "semulith-avr" / "src" / "definition.rs"


# ---------------------------------------------------------------------------- the definition

def diagram(text: str, where: str) -> Diagram:
    """The manual's opcode: `0000 11rd dddd rrrr` has the numbers `d` and `r`, whose bits stand in it from the top down."""
    words = [word.replace(" ", "") for word in text.split("/")]
    need(len(words) in (1, 2), f"{where}: an instruction has one or two words")
    for word in words:
        need(len(word) == 16, f"{where}: a word of {len(word)} bits")
    bits = "".join(words)
    mask = value = 0
    fields: dict[str, list[tuple[int, int]]] = {}
    at = len(bits)
    for kind, run in itertools.groupby(bits):
        width = len(list(run))
        at -= width
        if kind in "01":
            mask |= (1 << width) - 1 << at
            value |= ((1 << width) - 1 if kind == "1" else 0) << at
        else:
            fields.setdefault(kind, []).append((at, width))
    need(len(words) == 1 or mask >> 16 != 0, f"{where}: the first word decides")
    return Diagram(len(bits), mask, value, 0, 0, fields)


def name_of(syntax: str) -> str:
    return syntax.split(" ")[0]


def aliases(definition: Definition) -> list[tuple[str, str, str]]:
    """Section, syntax and meaning of each other name."""
    names = {name_of(r.syntax) for r in definition.rows}
    found = [(first(f, "page"), first(f, "syntax"), first(f, "is")) for whole in definition.forms for f in S.children(whole, "alias")]
    for _, syntax, meaning in found:
        need(name_of(meaning) in names, f"alias {syntax}: no row is called {name_of(meaning)}")
        need(syntax not in {r.syntax for r in definition.rows}, f"alias {syntax}: a row is written like that")
    need(len({syntax for _, syntax, _ in found}) == len(found), "two aliases are written alike")
    return found


def load(text: str, where: str) -> Definition:
    definition = Rows.load(text, where, SCHEMA, diagram)
    aliases(definition)
    return definition


# ---------------------------------------------------------------------------- one row's function

class Code(Rows.Code):
    """The lines of one row's function, with what only an AVR has."""

    VALUES = {
        "sub": Rows.Code.VALUES["sub"],
        "reg": "cpu.r({})",
        "pair": "cpu.pair({})",
        "load": "cpu.load(bus, {})",
        "program": "cpu.program(bus, {})",
        "pop": "cpu.pop(bus)",
        "pop-address": "cpu.pop_address(bus)",
    }
    CONDITIONS = {
        "eq": "({} == {})",
        "ne": "({} != {})",
        "bit": "({1} >> {0} & 1 != 0)",
        "clear": "({1} >> {0} & 1 == 0)",
        "status": "cpu.status({})",
        "no-status": "!cpu.status({})",
        "one-of": "matches!({}, {} | {})",
    }
    CHANGES = {
        "set": "cpu.set_r({}, {});",
        "set-pair": "cpu.set_pair({}, {});",
        "set-bit": "cpu.set_bit({}, {}, {});",
        "set-status": "cpu.set_status({}, {});",
        "set-io-bit": "cpu.set_io_bit(bus, {}, {}, {});",
        "store": "cpu.store(bus, {}, {});",
        "push": "cpu.push(bus, {});",
        "push-address": "cpu.push_address(bus, {});",
        "jump": "cpu.jump({});",
        "branch": "cpu.branch({});",
        "skip": "cpu.skip(bus);",
        "store-program": "cpu.store_program(bus, {}, {});",
        "break": "cpu.break_();",
        "sleep": "cpu.sleep(bus);",
        "watchdog-reset": "bus.watchdog_reset();",
    }
    FLAGS = ("c", "z", "n", "v", "s", "h", "t")
    SCOPE = {"next": "cpu.next"}
    BORROWS = "bus"

    def truth(self, e: S.Sexp) -> str:
        if isinstance(e, list) and str(e[0]) in ("bit", "clear") and e[1] == 0:  # nothing to shift
            return f"({self.grouped(e[2])} & 1 {'!=' if str(e[0]) == 'bit' else '=='} 0)"
        if isinstance(e, int):
            return "true" if e else "false"
        return super().truth(e)

    def special_value(self, op: str, args: list[S.Sexp], e: S.Sexp) -> str | None:
        if op != "low":
            return None
        need(isinstance(args[0], int) and 0 < args[0] < 32, f"{self.row.name}: {e}")
        return f"({self.grouped(args[1])} & {(1 << args[0]) - 1:#x})"


def function(row: Row, rules: dict[str, tuple[list[str], S.Sexp]]) -> str:
    code = Code(row, rules)
    undefined = first(row.form, "undefined-result")
    if undefined is not None:
        code.out(f"if {code.truth(undefined)} {{")
        code.out("    cpu.undefined_results += 1;")
        code.out("}")
    if row.cycles != 1:  # which every step begins with
        code.out(f"cpu.cost = {row.cycles};")
    code.effect(row.effect)
    body = "\n".join([*code.fields(), *code.lines])
    cpu, bus, op = (name if re.search(rf"\b{name}\b", body) else "_" + name for name in ("cpu", "bus", "op"))
    return "\n".join([
        f"/// `{row.syntax}`, {row.page}.",
        "#[inline]",
        f"fn {row.rust}<B: Bus>({cpu}: &mut Processor, {bus}: &mut B, {op}: u32) {{",
        body,
        "}",
        "",
    ])


HEAD = """//! The AVR instructions: patterns, names, and one function for each encoding.
//!
//! Generated by `scripts/gen_avr.py` from `definitions/avr/avre-plus.sexp`. Do not edit by hand.

use crate::arith;
use crate::processor::{Bus, Processor};

"""
ALIAS = """/// Another name for a row with some of its operands fixed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Alias {
    /// The manual's section.
    pub page: &'static str,
    /// How an assembler writes it.
    pub syntax: &'static str,
    /// What it means, in the syntax of a row.
    pub is: &'static str,
}
"""
EXECUTE = """/// Run the instruction `op`, whose row in [`PATTERNS`] is `row`. A number without a row does nothing.
#[inline]
pub fn execute<B: Bus>(cpu: &mut Processor, bus: &mut B, row: u8, op: u32) {
    match row {"""


def generate(definition: Definition) -> str:
    rows, others = definition.rows, aliases(definition)
    return "\n".join([
        HEAD + Rows.PATTERN,
        ALIAS,
        *Rows.patterns(rows),
        "/// The other names.",
        f"pub const ALIASES: [Alias; {len(others)}] = [",
        *(f'    Alias {{ page: "{page}", syntax: "{syntax}", is: "{meaning}" }},' for page, syntax, meaning in others),
        "];",
        "",
        *(function(r, definition.rules) for r in rows),
        EXECUTE,
        *(f"        {i} => {r.rust}(cpu, bus, op)," for i, r in enumerate(rows)),
        "        _ => {}",
        "    }",
        "}",
        "",
    ])


# ---------------------------------------------------------------------------- questions

def census(definition: Definition) -> tuple[dict[str, int], int, int]:
    long = [(r.diagram.mask >> 16, r.diagram.value >> 16) for r in definition.rows if r.diagram.length == 32]
    return Rows.census(definition, lambda word: any(word & mask == value for mask, value in long))


SAMPLE = """(instructions (id "sample") (source MANUAL)
  (rule (name signs) (takes result) (effect (seq (set-flag n (bit 7 result)) (set-flag z (eq (low 8 result) 0)))))
  (instruction (name plus) (page "6.1") (encoding "0000 11rd dddd rrrr") (syntax "PLUS Rd,Rr") (cycles 1)
    (effect (let result (add (reg d) (reg r)) (signs result) (set d result))))
  (instruction (name take) (page "6.2") (encoding "1001 000d dddd 1101") (syntax "TAKE Rd") (cycles 2) (undefined-result (one-of d 26 27))
    (effect (let at (pair 26) (set d (load at)) (set-pair 26 (add at 1)))))
  (instruction (name far) (page "6.3") (encoding "1001 010k kkkk 110k / kkkk kkkk kkkk kkkk") (syntax "FAR k") (cycles 3) (effect (jump k)))
  (instruction (name skip-set) (page "6.4") (encoding "1111 111r rrrr 0bbb") (syntax "SKIP Rr,b") (cycles 1) (effect (when (bit b (reg r)) (skip))))
  (alias (page "6.5") (syntax "TWICE Rd") (is "PLUS Rd,Rd")))
"""
REFUSALS = (
    ("two rows that share an encoding", "0000 11rd dddd rrrr", "1001 0r0d dddd rrrr", "share an encoding"),
    ("two rows with one name", "(name take)", "(name plus)", "two rows have one name"),
    ("an opcode one bit short", "1111 111r rrrr 0bbb", "1111 111r rrrr 0bb", "a word of 15 bits"),
    ("an opcode of three words", "110k / kkkk kkkk kkkk kkkk", "110k / kkkk kkkk kkkk kkkk / kkkk kkkk kkkk kkkk", "one or two words"),
    ("a field that no rule reads", "(bit b (reg r))", "(bit 1 (reg r))", "field b is read by no rule"),
    ("a name that nothing binds", "(set-pair 26 (add at 1))", "(set-pair 26 (add it 1))", "nothing binds it"),
    ("a name that is a field already", "(let at (pair 26) (set d (load at))", "(let d (pair 26) (set d (load at))", "cannot be bound"),
    ("a name that every row has", "(let result (add (reg d) (reg r)) (signs result) (set d result))", "(let next (reg r) (set d next))", "cannot be bound"),
    ("a flag that does not exist", "(set-flag n ", "(set-flag i ", "flag"),
    ("an effect as a value", "(set d result)", "(set d (jump 1))", "is no value"),
    ("a value as an effect", "(signs result) (set d result)", "(set d result) (add result 1)", "is no effect"),
    ("a width that no value has", "(low 8 result)", "(low 32 result)", "low"),
    ("an operator that does not exist", "(skip)", "(skips)", "skips"),
    ("an alias of nothing", '(is "PLUS Rd,Rd")', '(is "PLUSS Rd,Rd")', "no row is called PLUSS"),
    ("an alias that is a row", '(syntax "TWICE Rd")', '(syntax "TAKE Rd")', "a row is written like that"),
    ("two aliases that are written alike", '(is "PLUS Rd,Rd")))', '(is "PLUS Rd,Rd")) (alias (page "6.6") (syntax "TWICE Rd") (is "TAKE Rd")))', "written alike"),
    ("a section that is none", '"6.4"', '"7.4"', "page"),
)


def self_test() -> int:
    passed = failed = 0

    def arm(what: str, good: bool, said: str = "") -> None:
        nonlocal passed, failed
        passed, failed = passed + good, failed + (not good)
        print(f"{'PASS' if good else 'FAIL'}   {what}" + ("" if good else f": {said}"))

    sample = load(SAMPLE, "sample")
    text = formatted(generate(sample))
    arm("a number in two pieces is put together", "let f_r = (op >> 5) & 0x10 | op & 0xf;" in text, text)
    arm("a number in three pieces is put together", "let f_k = (op >> 3) & 0x3e0000 | op & 0x1ffff;" in text, text)
    arm("a row becomes a function with its note, its time and its effect", all(line in text for line in (
        "if matches!(f_d, 26 | 27) {", "cpu.undefined_results += 1;", "cpu.cost = 2;", "let read_2 = cpu.load(bus, at_1);", "cpu.set_r(f_d, read_2);")), text)
    arm("a long instruction has both words in its mask", "mask: 0xfe0e0000,\n        value: 0x940c0000," in text, text)
    arm("the other names are there", 'syntax: "TWICE Rd",\n    is: "PLUS Rd,Rd",' in text, text)
    with tempfile.TemporaryDirectory() as scratch:
        module = Path(scratch) / "definition.rs"
        module.write_text(text.replace("cpu.cost = 3;", "cpu.cost = 4;"), encoding="utf-8")
        arm("a module that was edited by hand is not current", not current(module, text), "current")
    count, long, none = census(sample)
    arm("every word is counted once", (count, long, none) == ({"take": 32, "skip-set": 256, "plus": 1024}, 64, 64160), str((count, long, none)))
    for what, old, new, reason in REFUSALS:
        need(SAMPLE.count(old) == 1, f"self-test: {old!r} stands {SAMPLE.count(old)} times")
        try:
            generate(load(SAMPLE.replace(old, new), "sample"))
            arm(f"refuses {what}", False, "accepted")
        except Refused as error:
            arm(f"refuses {what}", reason in str(error), str(error))
    print(f"GEN-AVR --self-test: {passed} pass / {failed} fail")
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
            print(f"{long:6} first word of a 32-bit instruction\n{none:6} without a meaning")
            return 0
        made = formatted(generate(definition))
        same = current(args.out, made)
        if args.check:
            print(f"gen_avr: {args.out} " + ("is what the definition gives" if same else "is NOT what the definition gives: `make sources`"))
            return 0 if same else 1
        if not same:
            args.out.write_text(made, encoding="utf-8")
        print(f"gen_avr: wrote {args.out}, {len(definition.rows)} encodings")
        return 0
    except (Refused, S.SexpError, Schema.SchemaError, OSError) as error:
        print(f"gen_avr: REFUSED: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
