#!/usr/bin/env python3
"""The Armv6-M assembler of Semulith against LLVM's: every instruction, and whole programs (`MCU-RP2040.1`).

    python3 scripts/compare_thumb_text.py [FILE ...]
    python3 scripts/compare_thumb_text.py --self-test

`scripts/compare_text.py` says what is compared. Here it is each halfword that is an instruction, 60,000 instructions of two halfwords, and a
sample program with labels, pools and data.

A few texts have two encodings, and LLVM refuses some instructions that the manual calls unpredictable. These are counted under their names.
Between code and data LLVM fills with an instruction that does nothing, and ours with zeros, so a file that is compared says `.balign N, 0`. It is
no part of `make check`."""
from __future__ import annotations

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import compare_text  # noqa: E402

SAMPLE = """
        .equ  LEDS, 1<<25
start:  ldr   r0, =0xd0000000
        ldr   r1, =LEDS
        ldr   r2, =LEDS          @ the same value, once in the pool
        str   r1, [r0, #0x24]
again:  str   r1, [r0, #0x1c]
        bl    wait
        b     again
        .ltorg
wait:   ldr   r3, count
one:    subs  r3, #1 ; bne one   // two in a line
        adr   r2, words
        ldm   r2!, {r4-r6}
        push  {r4, lr}
        pop   {r4, pc}
        .balign 4, 0
count:  .word 1000000
words:  .word wait, one - start, 'x'
        .byte 1, 2, 'a'+1
        .asciz "text; with @ signs\\n"
        .balign 8, 0
        .hword 0xfffe, 17
        .space 6
        .org  0x100
        nop
        ldr   r7, =0x12345678
"""


def relative(text: str) -> str:
    """A target as the distance from what R15 reads as, which LLVM's assembler takes without a relocation."""
    word, _, rest = text.partition(" ")
    if word in ("ldr", "adr") and "[" not in rest and "0x" in rest:
        register, target = rest.split(", ")
        distance = int(target, 16) - 4
        return f"ldr {register}, [pc, #{distance}]" if word == "ldr" else f"adr {register}, #{distance}"
    if word[0] == "b" and re.fullmatch("0x[0-9a-f]+", rest):
        distance = (int(rest, 16) - 4 + (1 << 31)) % (1 << 32) - (1 << 31)
        return f"{word} #{distance}"
    return text


def reason(op: str, text: str, other: str) -> str | None:
    """Why LLVM gives another answer that is as good."""
    word = text.split(" ")[0]
    registers = [int(r[1:]) if r[1:].isdigit() else {"sp": 13, "lr": 14, "pc": 15}[r] for r in re.findall(r"\b(?:r\d+|sp|lr|pc)\b", text)]
    if word == "cmp" and len(op) == 4 and op.startswith("45") and all(r < 8 for r in registers):
        return "a comparison of two low registers has a shorter form"
    if word == "add" and op in ("446d", "44ed") and other:
        return "SP is added to itself, in two forms"
    if word == "udf.w" and not other:
        return "LLVM has no UDF.W for this architecture"
    if word in ("msr", "mrs") and not other and registers and registers[0] in (13, 15):
        return "LLVM refuses SP and PC here, which are unpredictable"
    return None


THUMB = compare_text.Language(
    name="ARMV6M-TEXT", crate="semulith-armv6m", example="text", target=("--triple=thumbv6m-none-eabi", "--mcpu=cortex-m0plus"), before=".syntax unified\n",
    relative=relative, reason=reason, sample=SAMPLE,
    self_test=(
        ("a right pair", "1843", "adds r3, r0, r1", True), ("a wrong register", "1844", "adds r3, r0, r1", False),
        ("a branch to the right place", "d07f", "beq 0x102", True), ("a branch two bytes off", "d07e", "beq 0x102", False),
        ("a long branch back", "f7fffffe", "bl 0x0", True), ("a text that is none", "bf00", "nope", False),
        ("a comparison in its longer form", "4508", "cmp r0, r1", True), ("another instruction in that form", "4408", "adds r0, r1", False),
        ("a load from near the program", "4801", "ldr r0, 0x8", True), ("a register that LLVM refuses", "f3ef8d00", "mrs sp, apsr", True),
        ("a register that it takes", "f3ef8c01", "mrs r12, apsr", False),
    ), at_least=100_000)

if __name__ == "__main__":
    sys.exit(compare_text.main(THUMB, __doc__))
