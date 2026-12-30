#!/usr/bin/env python3
"""The Armv7-M assembler of Semulith against LLVM's: every instruction, and whole programs (`ARM-ALL.2`).

    python3 scripts/compare_thumb2_text.py [FILE ...]
    python3 scripts/compare_thumb2_text.py --self-test

`scripts/compare_text.py` says what is compared. Here it is each halfword that is an instruction, 300 instructions of each encoding with two
halfwords, half of them in an IT block, and a sample program.

LLVM refuses many instructions that the manual calls unpredictable, and a few texts have two encodings. These are counted under their names."""
from __future__ import annotations

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import compare_text  # noqa: E402

SAMPLE = """
        .equ  SCALE, 1<<4
start:  ldr   r0, =0xe000ed88    @ from the pool
        ldr   r1, [r0]
        orr   r1, r1, #0xf<<20
        str   r1, [r0]
        dsb
        isb
        movw  r2, #0x1234
        movt  r2, #0x2000
        vmov.f32 s0, #1.5
        vldr  s1, half
        vmla.f32 s0, s1, s1
        vcvt.s32.f32 s0, s0
        vmov  r3, s0
        cmp   r3, #SCALE
        itte  lt
        addlt r3, r3, #1
        lsllt r3, r3, #2
        movge r3, #0
        cbz   r3, last
again:  subs  r3, #1 ; bne again // two in a line
        bl    far
        ldrd  r4, r5, [sp, #-8]!
        strd  r4, r5, [sp], #8
        tbb   [pc, r3]
        .byte 1, 2
        ubfx  r6, r5, #3, #7
        push.w {r4-r11, lr}
        ldmia sp!, {r4-r11, pc}
        .ltorg
        .balign 4, 0
half:   .word 0x3f000000
last:   b.w   start
        .org  0x1000
far:    smlal r0, r1, r2, r3
        bx    lr
        .balign 4, 0
        .word start+1, far - start
"""
CONDITIONS = "eq ne cs cc mi pl vs vc hi ls ge lt gt le al nv".split()
NAMES = {"sp": 13, "lr": 14, "pc": 15}


def relative(text: str) -> str:
    """A target as the distance from what R15 reads as, which LLVM's assembler takes without a relocation."""
    word, _, rest = text.partition(" ")
    found = re.fullmatch(r"(.*?)(0x[0-9a-f]+)", rest)
    if word.startswith("it"):
        # An IT block that is asked for gets its instructions.
        other = CONDITIONS[CONDITIONS.index(rest) ^ 1]
        return text + "".join(f"; nop{rest if letter == 't' else other}" for letter in "t" + word[2:])
    if not found:
        return text
    distance = (int(found[2], 16) - 4 + (1 << 31)) % (1 << 32) - (1 << 31)
    if word.startswith(("ldr", "vldr", "pld", "pli")):
        return f"{word} {found[1]}[pc, #{distance}]"
    if word.startswith(("b", "cb", "adr")) and not word.startswith(("bic", "bfc", "bfi", "bkpt")):
        return f"{word} {found[1]}#{distance}"
    return text


def reason(op: str, text: str, other: str) -> str | None:
    """Why LLVM gives another answer that is as good."""
    word, _, rest = text.partition(" ")
    registers = [int(r[1:]) if r[1:].isdigit() else NAMES[r] for r in re.findall(r"\b(?:r\d+|sp|lr|pc)\b", rest)]
    if word.startswith("cmp") and op.startswith("45") and all(r < 8 for r in registers):
        return "a comparison of two low registers has a shorter form"
    if other:
        return None
    if 13 in registers or 15 in registers:
        return "LLVM refuses SP or PC here, which is unpredictable"
    if re.fullmatch(rf"(udf|csdb|p?ssbb)({'|'.join(CONDITIONS)})(\.w)?", word):
        return "LLVM gives this instruction no condition"
    if re.fullmatch("mul..\\.w", word):
        return "LLVM has no name for the long form of this product"
    base = re.fullmatch(r"(?P<base>\w+)!, \{(?P<moved>.*)\}|(?P<moved_too>.*), \[(?P<base_too>\w+)(\]|, .*\]!)(, #-?\d+)?", rest)
    if base and ("!" in rest or "], #" in rest) and (base["base"] or base["base_too"]) in (base["moved"] or base["moved_too"]).split(", "):
        return "LLVM refuses a base that is also written or loaded, which is unpredictable"
    if word.startswith(("ldrd", "umull", "umlal", "umaal", "smull", "smlal", "smlsld")) and registers[0] == registers[1]:
        return "LLVM refuses one register for two results, which is unpredictable"
    return None


THUMB2 = compare_text.Language(
    name="ARMV7M-TEXT", crate="semulith-armv7m", example="thumb2_text", target=("--triple=thumbv7em-none-eabi", "--mcpu=cortex-m4", "-arm-implicit-it=always"), before=".syntax unified\n", added="it",
    relative=relative, reason=reason, sample=SAMPLE,
    self_test=(
        ("a right pair", "eb010203", "add.w r2, r1, r3", True), ("a wrong register", "eb010203", "add.w r2, r1, r4", False),
        ("the short form of a sum", "18ca", "adds r2, r1, r3", True), ("the same in an IT block", "18ca", "addeq r2, r1, r3", True),
        ("the long form for the short one", "18ca", "adds.w r2, r1, r3", False),
        ("a constant", "f04f1201", "mov.w r2, #65537", True), ("another constant", "f04f1202", "mov.w r2, #65537", False),
        ("a block of three", "bf0a", "itet eq", True), ("a block of two", "bf0c", "itet eq", False),
        ("a branch back", "f7ffbffe", "b.w 0x0", True), ("a branch two bytes off", "f7ffbffd", "b.w 0x0", False),
        ("a load from near the program", "f8df0008", "ldr.w r0, 0xc", True), ("a number with a fraction", "eeb70a08", "vmov.f32 s0, #1.5", True),
        ("a text that is none", "bf00", "nope", False), ("a comparison in its longer form", "4508", "cmp r0, r1", True),
        ("another instruction in that form", "4408", "adds r0, r1", False),
        ("a register that LLVM refuses", "fb00fd01", "mul sp, r0, r1", True), ("a register that it takes", "fb00f201", "mul r3, r0, r1", False),
        ("a base that is loaded too", "f8500f04", "ldr r0, [r0, #4]!", True), ("another base", "f8510f04", "ldr r0, [r2, #4]!", False),
        ("two results in one register", "fba00001", "umull r0, r0, r0, r1", True), ("a condition where LLVM has none", "de01", "udfeq #1", True),
    ), at_least=170_000)

if __name__ == "__main__":
    sys.exit(compare_text.main(THUMB2, __doc__))
