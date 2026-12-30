#!/usr/bin/env python3
"""The Armv7-M instruction table and its functions, from `definitions/arm/v7m/` (`ARM-ALL.2`).

The definition holds one row per encoding: the diagram of the manual, the rule, the cycles. `schema/instructions-armv7m.sexp` declares its forms.
`scripts/gen_thumb.py` does the same for Armv6-M, and this script takes its language from there and adds what only Armv7-M has: the IT block, constants
of twelve bits, shifted operands, accesses that need not be aligned, exclusive accesses, division, saturation, coprocessors. It writes
`crates/semulith-armv7m/src/definition.rs`.

    python3 scripts/gen_thumb2.py [--out FILE]            write the file
    python3 scripts/gen_thumb2.py --check [--out FILE]    compare it with what is there (the DEF-GEN doctrine)
    python3 scripts/gen_thumb2.py --census                how many halfwords each 16-bit row takes
    python3 scripts/gen_thumb2.py --self-test             a small definition, and each refusal by its reason
"""
from __future__ import annotations

import dataclasses
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_sexp_schema as Schema  # noqa: E402
import gen_thumb as Thumb  # noqa: E402
import instruction_rows as Rows  # noqa: E402
import sexp as S  # noqa: E402
from instruction_rows import Definition, Refused, bare, current, first, formatted, need  # noqa: E402

ROOT = Rows.ROOT
SCHEMA = ROOT / "schema" / "instructions-armv7m.sexp"
SOURCE = ROOT / "definitions" / "arm" / "v7m"
OUT = ROOT / "crates" / "semulith-armv7m" / "src" / "definition.rs"


def load(text: str, where: str) -> Definition:
    return Rows.load(text, where, SCHEMA, Thumb.diagram)


class Code(Thumb.Code):
    """The lines of one row's function, with what only Armv7-M has."""

    ENDS = {**Thumb.Code.ENDS, "coprocessor": "Err(cpu.coprocessor({}))"}
    VALUES = {
        **Thumb.Code.VALUES,
        "expand": "arith::expand({})",
        "expand-carry": "arith::expand_carry({}, cpu.c)",
        "shift": "arith::shift({}, {}, {}, cpu.c)",
        "shift-carry": "arith::shift_carry({}, {}, {}, cpu.c)",
        "halves": "arith::halves({}, {})",
        "bytes": "arith::bytes({}, {}, {}, {})",
        "byte": "arith::byte({}, {})",
        "signed-byte": "arith::signed_byte({}, {})",
        "half": "arith::half({}, {})",
        "signed-half": "arith::signed_half({}, {})",
        "saturating-add": "arith::saturating_add({}, {})",
        "saturating-sub": "arith::saturating_sub({}, {})",
        "select": "arith::select(cpu.ge, {}, {})",
        "byte-differences": "arith::byte_differences({}, {})",
        "reverse-bytes": "arith::reverse_bytes({})",
        "reverse-bits": "arith::reverse_bits({})",
        "leading-zeros": "arith::leading_zeros({})",
        "mul-high": "arith::mul_high({}, {})",
        "mul-high-signed": "arith::mul_high_signed({}, {})",
        "signed-saturate": "arith::signed_saturate({}, {})",
        "unsigned-saturate": "arith::unsigned_saturate({}, {})",
        "divide-cycles": "arith::divide_cycles({}, {})",
        "divide-signed-cycles": "arith::divide_signed_cycles({}, {})",
        "refill": "cpu.options.refill",
        "s": "cpu.float.s[({}) as usize]",
        "float-status": "cpu.fpscr()",
        "float-add": "float::add({}, {}, &mut cpu.float.status)",
        "float-sub": "float::sub({}, {}, &mut cpu.float.status)",
        "float-mul": "float::mul({}, {}, &mut cpu.float.status)",
        "float-div": "float::div({}, {}, &mut cpu.float.status)",
        "float-mul-add": "float::mul_add({}, {}, {}, &mut cpu.float.status)",
        "float-sqrt": "float::sqrt({}, &mut cpu.float.status)",
        "float-constant": "float::constant({})",
        "float-from-half": "float::from_half({}, &mut cpu.float.status)",
        "float-to-half": "float::to_half({}, &mut cpu.float.status)",
    }
    CONDITIONS = {
        **Thumb.Code.CONDITIONS,
        "outside-it": "!cpu.inside_it()",
        "inside-it": "cpu.inside_it()",
        "mid-it": "cpu.mid_it()",
        "no-constant": "arith::no_constant({})",
        "no-dsp": "!cpu.options.dsp",
        "not-negative": "arith::not_negative({})",
        "no-room": "arith::no_room({}, {}, {})",
        "signed-overflow": "arith::signed_overflow({}, {})",
        "unsigned-overflow": "arith::unsigned_overflow({}, {})",
        "bad": "?",  # of any number of registers: see `truth`
    }
    CHANGES = {
        **Thumb.Code.CHANGES,
        "set-special": "cpu.set_special({}, {}, {});",
        "mask-interrupts": "cpu.mask_interrupts({}, {}, {});",
        "start-it": "cpu.start_it({});",
        "clear-exclusive": "cpu.clear_exclusive();",
        "set-q": "cpu.q = true;",
        "set-s": "cpu.float.s[({}) as usize] = {};",
        "set-float-flags": "cpu.set_float_flags({});",
        "set-float-status": "cpu.set_fpscr({});",
        "set-ge": "cpu.ge = ({}) as u8;",
    }
    # Values that can fail, like a load: their Rust text, and how many operands they have besides the size.
    FAILING = {
        "load-aligned": "cpu.load_aligned(env, {}, {})?",
        "load-user": "cpu.load_user(env, {}, {})?",
        "load-exclusive": "cpu.load_exclusive(env, {}, {})?",
        "store-exclusive": "cpu.store_exclusive(env, {}, {}, {})?",
    }
    DIVISIONS = {"divide": "cpu.divide({}, {})?", "divide-signed": "cpu.divide_signed({}, {})?"}
    STORES = {"store-aligned": "cpu.store_aligned(env, {}, {}, {})?;", "store-user": "cpu.store_user(env, {}, {}, {})?;"}
    # Values whose last operand, or whose last two, say yes or no.
    CHOICES = {
        "float-compare": ("float::compare({}, {}, {}, &mut cpu.float.status)", 1),
        "float-to-fixed": ("float::to_fixed({}, {}, {}, {}, {}, &mut cpu.float.status)", 2),
        "float-from-fixed": ("float::from_fixed({}, {}, {}, {}, {}, &mut cpu.float.status)", 2),
    }

    def refusals(self) -> list[tuple[str, str]]:
        return ([("!cpu.options.dsp", "Undefined")] if self.needs("dsp") else []) + super().refusals()

    def needs(self, extension: str) -> bool:
        return first(self.row.form, "extension") == extension

    def permission(self) -> list[str]:
        return ["cpu.may_use_float()?;"] if self.needs("fp") else []

    def preparation(self) -> list[str]:
        return ["cpu.begin_float(env)?;"] if self.needs("fp") else []

    def special_bind(self, name: str, e: S.Sexp) -> str | None:
        if not (isinstance(e, list) and str(e[0]) == "load-singles"):
            return super().special_bind(name, e)
        self.access()
        rust = self.named(name, f"cpu.load_singles(env, {bare(self.value(e[1]))}, {bare(self.value(e[2]))})?")
        self.lists.add(rust)
        return rust

    def truth(self, e: S.Sexp) -> str:
        op = str(e[0]) if isinstance(e, list) else ""
        if "::" in self.CONDITIONS.get(op, ""):
            return self.CONDITIONS[op].format(*(bare(self.value(x)) for x in e[1:]))
        if op == "bad":  # the manual's `d IN {13,15}`
            text = " || ".join(f"matches!({self.value(x)}, 13 | 15)" for x in e[1:])
            return f"({text})" if len(e) > 2 else text
        if op in ("and", "or") and any(isinstance(x, list) and str(x[0]) in self.CONDITIONS for x in e[1:]):
            return "(" + (" && " if op == "and" else " || ").join(self.truth(x) for x in e[1:]) + ")"
        return super().truth(e)

    def special_value(self, op: str, args: list[S.Sexp], e: S.Sexp) -> str | None:
        if op in self.FAILING:
            self.access()
            return self.FAILING[op].format(self.width(e, args[0]), *(bare(self.value(x)) for x in args[1:]))
        if op in self.CHOICES:
            pattern, choices = self.CHOICES[op]
            values = [self.value(x) for x in args[:-choices]] + [{0: "false", 1: "true"}.get(x) if isinstance(x, int) else self.truth(x) for x in args[-choices:]]
            return pattern.format(*map(bare, values))
        if op in self.DIVISIONS:
            self.access()
            return self.DIVISIONS[op].format(*(bare(self.value(x)) for x in args))
        return super().special_value(op, args, e)

    def special_effect(self, op: str, args: list[S.Sexp], e: S.Sexp) -> bool:
        if op in self.STORES:
            self.access()
            self.out(self.STORES[op].format(self.width(e, args[0]), *(bare(self.value(x)) for x in args[1:])))
            return True
        if op == "store-singles":
            self.access()
            self.out("cpu.store_singles(env, {}, {}, {})?;".format(*(bare(self.value(x)) for x in args)))
            return True
        if op == "set-singles":
            values = self.value(args[2])
            need(values in self.lists, f"{self.row.name}: {args[2]} is no list")
            self.out(f"cpu.set_singles({bare(self.value(args[0]))}, {bare(self.value(args[1]))}, &{values});")
            self.changed = op
            return True
        return super().special_effect(op, args, e)


HEAD = """//! The Armv7-M instructions: patterns, names, and one function for each encoding.
//!
//! Generated by `scripts/gen_thumb2.py` from `definitions/arm/v7m/`. Do not edit by hand.

use crate::arith;
use crate::float;
use crate::processor::{Processor, Stop};
use crate::special;
use semulith_core::env::Environment;

"""


def generate(definition: Definition) -> str:
    return Thumb.generate(definition, HEAD, Code).replace("row: u8", "row: u16").replace("pub const PATTERNS", "pub static PATTERNS")


SAMPLE = """(instructions (id "sample") (source MANUAL) (cycles-source MANUAL)
  (instruction (name constant) (page "A1.1.1") (encoding "11110 i:1 00010 0 1111 / 0 imm3:3 Rd:4 imm8:8") (syntax "CONSTANT") (cycles 1)
    (unpredictable (or (bad Rd) (no-constant (concat i imm3 imm8))))
    (effect (set Rd (expand (concat i imm3 imm8)))))
  (instruction (name ratio) (page "A1.1.2") (encoding "111110111001 Rn:4 / (1)(1)(1)(1) Rd:4 1111 Rm:4") (syntax "RATIO")
    (cycles-by (divide-signed-cycles (r Rn) (r Rm)))
    (effect (set Rd (divide-signed (r Rn) (r Rm)))))
  (instruction (name join) (page "A1.1.3") (encoding "111010101100 Rn:4 / 0000 Rd:4 0000 Rm:4") (syntax "JOIN") (cycles 1) (extension dsp)
    (unpredictable (bad Rn Rm))
    (effect (set Rd (halves (r Rn) (r Rm)))))
  (instruction (name choose) (page "A1.1.9") (encoding "111110101010 Rn:4 / 1111 Rd:4 1000 Rm:4") (syntax "CHOOSE") (cycles 1) (extension dsp)
    (effect (let sum (add (signed-half 1 (r Rn)) (byte 2 (r Rm)))
      (set Rd (select sum (r Rm))) (when (no-room sum 1 2) (set-q)) (set-ge (concat (not-negative sum) (not-negative (r Rm)))))))
  (instruction (name reserve) (page "A1.1.4") (encoding "111010000101 Rn:4 / Rt:4 (1)(1)(1)(1) imm8:8") (syntax "RESERVE") (cycles 2)
    (effect (set Rt (load-exclusive 4 (add (r Rn) (mul imm8 4))))))
  (instruction (name write) (page "A1.1.5") (encoding "111010000100 Rn:4 / Rt:4 (1)(1)(1)(1) imm8:8") (syntax "WRITE") (cycles 2)
    (effect (seq (store-aligned 4 (add (r Rn) imm8) (r Rt)) (set Rn 0))))
  (instruction (name low) (page "A1.1.6") (encoding "01 a:4 0000000 Rd:3") (syntax "LOW") (cycles 1) (see high)
    (effect (when (outside-it) (set Rd a))))
  (instruction (name high) (page "A1.1.7") (encoding "0100 b:9 Rd:3") (syntax "HIGH") (cycles 1) (effect (set Rd b)))
  (instruction (name other) (page "A1.1.8") (encoding "11101110 x:4 y:4 / z:4 number:4 w:8") (syntax "OTHER") (cycles 1)
    (ignored x) (ignored y) (ignored z) (ignored w)
    (effect (coprocessor number))))
"""
REFUSALS = (
    ("two rows that share an encoding", " (see high)", "", "share an encoding"),
    ("two rows of which each wants to be first", '(syntax "HIGH") (cycles 1)', '(syntax "HIGH") (cycles 1) (see low)', "not exactly one names the other"),
    ("a register that changes before a store", "(seq (store-aligned 4 (add (r Rn) imm8) (r Rt)) (set Rn 0))", "(seq (set Rn 0) (store-aligned 4 (add (r Rn) imm8) (r Rt)))",
     "could not be repeated"),
    ("a register that changes before a division", "(set Rd (divide-signed (r Rn) (r Rm)))", "(seq (set Rn 0) (set Rd (divide-signed (r Rn) (r Rm))))",
     "could not be repeated"),
    ("a register that changes before a load", "(set Rt (load-exclusive 4 (add (r Rn) (mul imm8 4))))",
     "(seq (set Rn 0) (set Rt (load-exclusive 4 (add (r Rn) (mul imm8 4)))))", "could not be repeated"),
    ("an access of three bytes", "(load-exclusive 4 ", "(load-exclusive 3 ", "1, 2 or 4 bytes"),
    ("an extension that is none", "(syntax \"JOIN\") (cycles 1) (extension dsp)", "(syntax \"JOIN\") (cycles 1) (extension fpu)", "extension"),
    ("an effect as a value", "(set Rd a)", "(set Rd (start-it a))", "is no value"),
)


def self_test() -> int:
    passed = failed = 0

    def arm(what: str, good: bool, said: str = "") -> None:
        nonlocal passed, failed
        passed, failed = passed + good, failed + (not good)
        print(f"{'PASS' if good else 'FAIL'}   {what}" + ("" if good else f": {said}"))

    sample = load(SAMPLE, "sample")
    text = formatted(generate(sample))
    names = [r.name for r in sample.rows]
    arm("a row stands before the one that names it, whichever has more fixed bits", names.index("high") < names.index("low"), str(names))
    ring = [dataclasses.replace(row, see=(after.name,)) for row, after in zip(sample.rows[:3], sample.rows[1:3] + sample.rows[:1])]
    try:
        Rows.in_order(ring)
        arm("refuses three rows of which each wants to stand behind the next", False, "accepted")
    except Refused as error:
        arm("refuses three rows of which each wants to stand behind the next", "leads back to itself" in str(error), str(error))
    for what, lines in (
        ("a constant is made and refused by functions", ("if matches!(f_rd, 13 | 15) || arith::no_constant(", "arith::expand(")),
        ("a division can fail and says its own time", ("cpu.divide_signed(cpu.r(f_rn), cpu.r(f_rm))?", "cpu.cost = arith::divide_signed_cycles(")),
        ("an extension that is not there is asked for first", ("if !cpu.options.dsp {\n        return Err(Stop::Undefined);",)),
        ("the accesses of Armv7-M have functions of their own", ("cpu.load_exclusive(env, 4, ", "cpu.store_aligned(env, 4, ")),
        ("the state of the IT block is a condition", ("if !cpu.inside_it() {",)),
        ("halves, bytes and the flags GE have functions and words of their own", ("arith::signed_half(1, cpu.r(f_rn)).wrapping_add(arith::byte(2, cpu.r(f_rm)))",
            "arith::select(cpu.ge, ", "if arith::no_room(sum_1, 1, 2) {", "cpu.ge = ((u32::from(arith::not_negative(sum_1)) << 1)", "| u32::from(arith::not_negative(")),
        ("a coprocessor ends the instruction", ("Err(cpu.coprocessor(f_number))",)),
        ("there are more rows than a byte can number", ("row: u16",)),
    ):
        arm(what, all(line in text for line in lines), text)
    dsp = text[text.index("fn join"):]
    arm("without the extension the bits mean nothing, whatever the operands", dsp.index("options.dsp") < dsp.index("matches!"), dsp)
    with tempfile.TemporaryDirectory() as scratch:
        module = Path(scratch) / "definition.rs"
        module.write_text(text, encoding="utf-8")
        arm("a module as it was written is current", current(module, text), "not current")
        module.write_text(text.replace("cpu.cost = 2;", "cpu.cost = 1;"), encoding="utf-8")
        arm("a module that was edited by hand is not", not current(module, text), "current")
    # The same rows in two files of a folder, the rules in the first; and a second file that belongs to another definition.
    at = SAMPLE.rindex("  (instruction ")
    second = '(instructions (id "sample") (source A) (cycles-source B)\n' + SAMPLE[at:]
    with tempfile.TemporaryDirectory() as scratch:
        folder = Path(scratch)
        (folder / "a.sexp").write_text(SAMPLE[:at] + ")\n", encoding="utf-8")
        (folder / "b.sexp").write_text(second, encoding="utf-8")
        both = [r.name for r in load(Rows.read(folder), "two files").rows]
        arm("a definition can have several files", both == names, str(both))
        (folder / "b.sexp").write_text(second.replace('"sample"', '"other"'), encoding="utf-8")
        try:
            load(Rows.read(folder), "two files")
            arm("refuses files of two definitions", False, "accepted")
        except Refused as error:
            arm("refuses files of two definitions", "more than one id" in str(error), str(error))
    count, long, none = Thumb.census(sample)
    arm("every halfword is counted once", (count, long, none) == ({"high": 4096, "low": 96}, 6144, 55200), str((count, long, none)))
    for what, old, new, reason in REFUSALS:
        need(SAMPLE.count(old) == 1, f"self-test: {old!r} stands {SAMPLE.count(old)} times")
        try:
            generate(load(SAMPLE.replace(old, new), "sample"))
            arm(f"refuses {what}", False, "accepted")
        except (Refused, Schema.SchemaError) as error:
            arm(f"refuses {what}", reason in str(error), str(error))
    print(f"GEN-THUMB2 --self-test: {passed} pass / {failed} fail")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(Thumb.main("gen_thumb2", __doc__, SOURCE, OUT, load, generate, self_test))
