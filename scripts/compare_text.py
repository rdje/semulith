"""One of Semulith's assemblers against LLVM's: every instruction, and whole programs. `compare_thumb_text.py`, `compare_thumb2_text.py`,
`compare_avr_text.py` and `compare_riscv_text.py` use it.

An example program of a processor's crate writes each instruction as text. LLVM's assembler reads that text, and must make the same instruction of
it. Then a sample program and each FILE is assembled by both, and the bytes must be the same. What a processor adds is a `Language`: its names for
LLVM, a sample, and the reasons for which LLVM may give another answer. Every other difference is printed, and the exit status is 1.

It needs the pinned clang of `scripts/riscv_toolchain.py`, with its neighbour `llvm-mc`."""
from __future__ import annotations

import argparse
import collections
import re
import subprocess
from dataclasses import dataclass
from pathlib import Path
from typing import Callable

import riscv_toolchain

ROOT = Path(__file__).resolve().parent.parent


@dataclass(frozen=True)
class Language:
    name: str  # in the messages
    crate: str
    example: str  # its program that writes the texts; two crates of one name for it would share one file
    target: tuple[str, ...]  # what LLVM is told
    before: str  # the first lines of a text for LLVM
    relative: Callable[[str], str]  # a text as LLVM takes it, without a relocation
    reason: Callable[[str, str, str], str | None]  # why another answer is as good: (instruction, text, LLVM's)
    sample: str
    self_test: tuple[tuple[str, str, str, bool], ...]  # (what, instruction, text, whether it is to be taken as right)
    at_least: int  # so many texts have to be the same
    added: str = ""  # an instruction that LLVM puts before another one of its own accord
    several: bool = False  # whether one text can stand for several instructions

    @property
    def work(self) -> Path:
        return ROOT / "target" / self.name.lower()


def assembled(language: Language, mc: Path, texts: list[str]) -> list[str]:
    """What LLVM makes of each text: digits, or nothing if it refuses. Each text gets a label, so that the listing says which text an answer is for."""
    source = language.before + "".join(f"text_{i}: {language.relative(t)}\n" for i, t in enumerate(texts))
    done = subprocess.run([str(mc), *language.target, "--show-encoding"], input=source, capture_output=True, text=True, check=False)
    first = language.before.count("\n") + 1
    refused = {int(line) - first for line in re.findall(r"^<stdin>:(\d+):\d+: error", done.stderr, re.M)}
    listed = re.split(r"^text_\d+:.*\n", done.stdout, flags=re.M)[1:]
    if done.returncode < 0 or len(listed) != len(texts):
        raise SystemExit(f"{language.name}: LLVM answered {len(listed)} of {len(texts)} texts, exit status {done.returncode}")
    answers, open_ones = [], []
    for i, (text, answer) in enumerate(zip(texts, listed)):
        made = [(word, code.split(",")) for word, code in re.findall(r"^\s*(\S+).*encoding: \[([^\]]*)\]", answer, re.M)]
        if i in refused or not made:
            answers.append("")
            continue
        codes = [code for word, code in made if word != language.added or text.startswith(word)]
        code = [part for one in codes for part in one] if language.several else codes[0]
        if all(re.fullmatch("0x[0-9a-f]{2}", part.strip()) for part in code):
            answers.append(digits([int(part, 16) for part in code]))
        else:  # the listing leaves a place open
            open_ones.append((i, len(code)))
            answers.append("")
    if open_ones:
        code = in_object(language, mc, "".join(f"{language.relative(texts[i])}\n" for i, _ in open_ones))
        if len(code) != sum(length for _, length in open_ones):
            raise SystemExit(f"{language.name}: LLVM's object has another length than its listing")
        for i, length in open_ones:
            answers[i], code = digits(code[:length]), code[length:]
    return answers


def digits(code) -> str:
    """Bytes as halfwords, each with its upper half first."""
    return "".join(f"{code[at + 1]:02x}{code[at]:02x}" for at in range(0, len(code), 2))


def in_object(language: Language, mc: Path, source: str) -> bytes:
    """The bytes in the object that LLVM makes, which no relocation may be going to change."""
    made, image = language.work / "texts.o", language.work / "texts.bin"
    subprocess.run([str(mc), *language.target, "--filetype=obj", "-o", str(made)], input=language.before + source, text=True, check=True)
    left = subprocess.run([str(mc.parent / "llvm-readobj"), "-r", str(made)], capture_output=True, text=True, check=True).stdout
    if "R_" in left:
        raise SystemExit(f"{language.name}: LLVM leaves a place open for its linker")
    subprocess.run([str(mc.parent / "llvm-objcopy"), "-O", "binary", "-j", ".text", str(made), str(image)], check=True)
    return image.read_bytes()


def compared(language: Language, mc: Path, pairs: list[tuple[str, str]]) -> tuple[collections.Counter, list[str]]:
    same, wrong = collections.Counter(), []
    for (op, text), other in zip(pairs, assembled(language, mc, [t for _, t in pairs])):
        name = "the same" if other == op else language.reason(op, text, other)
        if name:
            same[name] += 1
        else:
            wrong.append(f"{op}  {text}: LLVM says {other or 'no'}")
    return same, wrong


def program(language: Language, mc: Path, ours: Path, file: Path) -> bool:
    """Whether both make the same bytes of a file."""
    source, made = language.work / "source.s", language.work / "source.o"
    source.write_text(language.before + file.read_text(encoding="utf-8"), encoding="utf-8")
    subprocess.run([str(mc), *language.target, "--filetype=obj", str(source), "-o", str(made)], check=True)
    linked, image = language.work / "source.elf", language.work / "source.bin"
    lld = riscv_toolchain.select(language.work).lld
    subprocess.run([*lld, "--image-base=0", "-Ttext=0", "-e", "0", str(made), "-o", str(linked)], check=True)
    subprocess.run([str(mc.parent / "llvm-objcopy"), "-O", "binary", "-j", ".text", str(linked), str(image)], check=True)
    mine = bytes.fromhex(subprocess.run([str(ours), str(file)], capture_output=True, text=True, check=True).stdout)
    theirs = image.read_bytes()
    at = next((i for i in range(max(len(mine), len(theirs))) if mine[i:i + 1] != theirs[i:i + 1]), None)
    print(f"{file.name}: " + (f"{len(mine)} bytes, the same" if at is None else f"differs at {at:#x}: {mine[at:at + 8].hex()} and {theirs[at:at + 8].hex()}"))
    return at is None


def self_test(language: Language, mc: Path) -> int:
    """It has to see a wrong encoding, a wrong target and a text that is none."""
    passed = failed = 0
    for what, op, text, good in language.self_test:
        said = not compared(language, mc, [(op, text)])[1]
        passed, failed = passed + (said == good), failed + (said != good)
        print(f"{'PASS' if said == good else 'FAIL'}   {what}")
    print(f"{language.name} --self-test: {passed} pass / {failed} fail")
    return 1 if failed else 0


def main(language: Language, description: str) -> int:
    parser = argparse.ArgumentParser(description=description.split("\n")[0])
    parser.add_argument("files", nargs="*", type=Path)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    language.work.mkdir(parents=True, exist_ok=True)
    try:
        mc = Path(riscv_toolchain.select(language.work).clang).resolve().parent / "llvm-mc"
    except riscv_toolchain.Refusal as error:
        print(f"{language.name}: NOT RUN — {error}")
        return 2
    if args.self_test:
        return self_test(language, mc)
    build = subprocess.run(["cargo", "build", "--release", "--offline", "--locked", "-q", "-p", language.crate, "--example", language.example], cwd=ROOT, check=False)
    if build.returncode:
        return 2
    ours = ROOT / "target" / "release" / "examples" / language.example
    pairs = [tuple(line.split(" ", 1)) for line in subprocess.run([str(ours)], capture_output=True, text=True, check=True).stdout.splitlines()]
    same, wrong = compared(language, mc, pairs)
    for name, count in same.most_common():
        print(f"{count:7} {name}")
    print(f"{len(wrong):7} different", *wrong[:40], sep="\n")
    sample = language.work / "sample.s"
    sample.write_text(language.sample, encoding="utf-8")
    good = [program(language, mc, ours, file) for file in [sample, *args.files]]
    return 0 if not wrong and all(good) and same["the same"] >= language.at_least else 1
