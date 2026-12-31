#!/usr/bin/env python3
"""The RISC-V assembler of Semulith against LLVM's: every instruction, and whole programs (`MCU-RP2350.3`).

    python3 scripts/compare_riscv_text.py [FILE ...]
    python3 scripts/compare_riscv_text.py --self-test

`scripts/compare_text.py` says what is compared. Here it is 300 instructions of each row of the Hazard3 with 32 bits, 300 of each short name,
and a sample program. The instructions that only the Hazard3 has are not among them, because LLVM does not know them."""
from __future__ import annotations

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import compare_text  # noqa: E402

SAMPLE = """
        .equ  SCALE, 1<<4
start:  la    sp, stack          # two instructions, from here
        li    a0, 0x40028004
        li    a1, -5 ; li a2, 0x7000
        lui   a3, 0x12345
        addi  a3, a3, SCALE
        call  far
again:  addi  a1, a1, 1
        bnez  a1, again
        lw    a4, (sp)
        lw    a5, -4(sp)
        sw    a5, SCALE+16(a0)
        amoadd.w.aqrl t0, a1, (sp)
        lr.w  t1, (sp)
        sc.w.rl t2, t1, (sp)
        csrr  t0, mhartid
        csrw  mscratch, t0
        csrsi mstatus, 8
        fence rw, w
        fence.i
        bgtu  a1, a2, start
        sh2add a1, a1, a2
        bseti a1, a1, 31
        j     start
        .balign 16, 0
stack:  .word 1, start, far - start
        .half 0x1234, 7
        .ascii "text"
        .org  0x3000
far:    mulhu a0, a1, a2
        tail  start
"""


def relative(text: str) -> str:
    """A target as the distance from the instruction, which LLVM's assembler takes without a relocation."""
    word, _, rest = text.partition(" ")
    found = re.fullmatch(r"(.*?)(0x[0-9a-f]+)", rest)
    if not found or word not in ("j", "jal") and (word[0] != "b" or word in ("bclri", "bexti", "binvi", "bseti")):
        return text
    distance = (int(found[2], 16) + (1 << 31)) % (1 << 32) - (1 << 31)
    return f"{word} {found[1]}.{distance:+}"


RISCV = compare_text.Language(
    name="RISCV-TEXT", crate="semulith-core", example="riscv_text",
    target=("--triple=riscv32", "--mattr=+m,+a,+zicsr,+zifencei,+zba,+zbb,+zbs,+zbkb,+zbkx,-c,-relax", "--riscv-no-aliases"),
    before="", relative=relative, reason=lambda op, text, other: None, sample=SAMPLE,
    self_test=(
        ("a difference in place of a sum", "05334062", "add x10, x6, x4", False),
        ("a sum with its registers in their places", "05330043", "add x10, x6, x4", True),
        ("a branch to the instruction itself", "00630000", "beq x0, x0, 0x0", True),
        ("the same branch, two bytes further", "00630000", "beq x0, x0, 0x2", False),
        ("a branch back", "0ee3fe00", "beqz x0, 0xfffffffc", True),
        ("a number of two instructions", "5537123405136785", "li x10, 0x12345678", True),
        ("the first of them alone", "55371234", "li x10, 0x12345678", False),
        ("a register that there is not", "05330043", "add x10, x6, x32", False),
    ),
    at_least=40_000, several=True,
)

if __name__ == "__main__":
    sys.exit(compare_text.main(RISCV, __doc__))
