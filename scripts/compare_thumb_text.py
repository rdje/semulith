#!/usr/bin/env python3
"""The Armv6-M assembler of Semulith against LLVM's: every instruction, and whole programs (`MCU-RP2040.1`).

    python3 scripts/compare_thumb_text.py [FILE ...]
    python3 scripts/compare_thumb_text.py --self-test

`semulith_armv6m::asm` writes each instruction as text. LLVM's assembler reads that text, and must make the same instruction of it. That is
done for each halfword that is an instruction, and for 60,000 instructions of two halfwords. Then a sample program with labels, pools and data,
and each FILE, is assembled by both, and the bytes must be the same.

A few texts have two encodings, and LLVM refuses some instructions that the manual calls unpredictable. These are counted under their
names; every other difference is printed, and the exit status is 1. Between code and data LLVM fills with an instruction that does nothing, and
ours with zeros, so a file that is compared says `.balign N, 0`. It needs the pinned clang of `scripts/riscv_toolchain.py`, with its neighbour `llvm-mc`. It is no part of `make check`."""
from __future__ import annotations

import argparse
import collections
import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import riscv_toolchain  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
WORK = ROOT / "target" / "armv6m-text"
TARGET = "--triple=thumbv6m-none-eabi"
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


def assembled(mc: Path, texts: list[str]) -> list[str]:
    """What LLVM makes of each text: digits, or nothing if it refuses."""
    source = ".syntax unified\n" + "".join(f"{relative(t)}\n" for t in texts)
    done = subprocess.run([str(mc), TARGET, "--mcpu=cortex-m0plus", "--show-encoding"], input=source, capture_output=True, text=True, check=False)
    refused = {int(line) - 2 for line in re.findall(r"^<stdin>:(\d+):\d+: error", done.stderr, re.M)}
    codes = re.findall(r"encoding: \[([^\]]*)\]", done.stdout)
    answers, following = [], iter(codes)
    for i in range(len(texts)):
        if i in refused:
            answers.append("")
            continue
        code = [part.strip() for part in next(following).split(",")]
        halves = [code[at + 1][2:] + code[at][2:] for at in range(0, len(code), 2)]
        answers.append("".join(halves))
    if next(following, None) is not None:
        raise SystemExit("ARMV6M-TEXT: LLVM gave more answers than there were texts")
    return answers


def compared(mc: Path, pairs: list[tuple[str, str]]) -> tuple[collections.Counter, list[str]]:
    same, wrong = collections.Counter(), []
    for (op, text), other in zip(pairs, assembled(mc, [t for _, t in pairs])):
        name = "the same" if other == op else reason(op, text, other)
        if name:
            same[name] += 1
        else:
            wrong.append(f"{op}  {text}: LLVM says {other or 'no'}")
    return same, wrong


def program(mc: Path, ours: Path, file: Path) -> bool:
    """Whether both make the same bytes of a file."""
    WORK.mkdir(parents=True, exist_ok=True)
    source, made = WORK / "source.s", WORK / "source.o"
    source.write_text(".syntax unified\n" + file.read_text(encoding="utf-8"), encoding="utf-8")
    subprocess.run([str(mc), TARGET, "--mcpu=cortex-m0plus", "--filetype=obj", str(source), "-o", str(made)], check=True)
    linked, image = WORK / "source.elf", WORK / "source.bin"
    lld = riscv_toolchain.select(WORK).lld
    subprocess.run([*lld, "--image-base=0", "-Ttext=0", "-e", "0", str(made), "-o", str(linked)], check=True)
    subprocess.run([str(mc.parent / "llvm-objcopy"), "-O", "binary", "-j", ".text", str(linked), str(image)], check=True)
    mine = bytes.fromhex(subprocess.run([str(ours), str(file)], capture_output=True, text=True, check=True).stdout)
    theirs = image.read_bytes()
    at = next((i for i in range(max(len(mine), len(theirs))) if mine[i:i + 1] != theirs[i:i + 1]), None)
    print(f"{file.name}: " + (f"{len(mine)} bytes, the same" if at is None else f"differs at {at:#x}: {mine[at:at + 8].hex()} and {theirs[at:at + 8].hex()}"))
    return at is None


def self_test(mc: Path) -> int:
    """It has to see a wrong encoding, a wrong target and a text that is none."""
    passed = failed = 0
    for what, op, text, good in (
        ("a right pair", "1843", "adds r3, r0, r1", True), ("a wrong register", "1844", "adds r3, r0, r1", False),
        ("a branch to the right place", "d07f", "beq 0x102", True), ("a branch two bytes off", "d07e", "beq 0x102", False),
        ("a long branch back", "f7fffffe", "bl 0x0", True), ("a text that is none", "bf00", "nope", False),
        ("a comparison in its longer form", "4508", "cmp r0, r1", True), ("another instruction in that form", "4408", "adds r0, r1", False),
        ("a load from near the program", "4801", "ldr r0, 0x8", True), ("a register that LLVM refuses", "f3ef8d00", "mrs sp, apsr", True),
        ("a register that it takes", "f3ef8c01", "mrs r12, apsr", False),
    ):
        said = not compared(mc, [(op, text)])[1]
        passed, failed = passed + (said == good), failed + (said != good)
        print(f"{'PASS' if said == good else 'FAIL'}   {what}")
    print(f"ARMV6M-TEXT --self-test: {passed} pass / {failed} fail")
    return 1 if failed else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("files", nargs="*", type=Path)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    WORK.mkdir(parents=True, exist_ok=True)
    try:
        mc = Path(riscv_toolchain.select(WORK).clang).resolve().parent / "llvm-mc"
    except riscv_toolchain.Refusal as error:
        print(f"ARMV6M-TEXT: NOT RUN — {error}")
        return 2
    if args.self_test:
        return self_test(mc)
    build = subprocess.run(["cargo", "build", "--release", "--offline", "--locked", "-q", "-p", "semulith-armv6m", "--example", "text"], cwd=ROOT, check=False)
    if build.returncode:
        return 2
    ours = ROOT / "target" / "release" / "examples" / "text"
    pairs = [tuple(line.split(" ", 1)) for line in subprocess.run([str(ours)], capture_output=True, text=True, check=True).stdout.splitlines()]
    same, wrong = compared(mc, pairs)
    for name, count in same.most_common():
        print(f"{count:7} {name}")
    print(f"{len(wrong):7} different", *wrong[:40], sep="\n")
    sample = WORK / "sample.s"
    sample.write_text(SAMPLE, encoding="utf-8")
    good = [program(mc, ours, file) for file in [sample, *args.files]]
    return 0 if not wrong and all(good) and same["the same"] > 100_000 else 1


if __name__ == "__main__":
    sys.exit(main())
