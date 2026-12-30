#!/usr/bin/env python3
"""Random programs on Semulith's AVR processor and on QEMU's Arduino UNO, register by register, before every instruction (`MCU-AVR.1`).

    python3 scripts/compare_avr.py [--first N] [--count N] [--steps N]
    python3 scripts/compare_avr.py --self-test

A program fills the whole memory of an ATmega328P with instructions of the definition, so that every jump finds one. It is compared until the first
difference or until it stops. The same seed gives the same program.

What is not here: SLEEP, BREAK and SPM, which end or leave the program on one of the two sides; the operands with which the manual calls a result
undefined, as LD R26, X+ has; interrupts and devices, which QEMU's machine has otherwise; cycles, which QEMU does not count.

QEMU 11.1.1 does some things otherwise than this engine, and a program ends where it meets one. Its program counter does not go round at the end of
the memory, and its stack pointer not below 0. It runs a return or an indirect jump that is skipped. It reaches a register by its address among the
data once: after that, it reads 0 there and forgets what is written, so the first such access is compared and nothing behind it. An access with
a pointer changes the pointer last, which shows if the address is the pointer's own register. And a call whose return address goes to such a place
is begun again when one byte of it is already stored, so three go to the stack. The tool counts these ends.

It needs `qemu-system-avr`, and is no part of `make check`."""
from __future__ import annotations

import argparse
import collections
import os
import random
import re
import shutil
import signal
import struct
import subprocess
import sys
import tempfile
import threading
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gen_avr as G  # noqa: E402
from instruction_rows import first  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
WORK = ROOT / "target" / "avr-compare"
WORDS = 1 << 14
NAMES = ["pc", "sp", "sreg", *(f"r{i}" for i in range(32))]
SKIPS = {"cpse", "sbrc", "sbrs", "sbic", "sbis"}
RUN_THOUGH_SKIPPED = {"ret", "reti", "ijmp", "icall"}
ABSENT = {"sleep", "break", "spm"}
RARE = {"rjmp", "jmp", "rcall", "call", "ret", "reti", "ijmp", "icall", "bset", "bclr"}
POINTERS = {"x": 26, "y": 28, "z": 30}
CALLS = {"rcall", "call", "icall"}


class Programs:
    def __init__(self) -> None:
        self.rows = [r for r in G.load(G.SOURCE.read_text(encoding="utf-8"), str(G.SOURCE)).rows if r.name not in ABSENT]
        self.by_name = {r.name: r for r in self.rows}
        self.weights = [1 if r.name in RARE else 4 for r in self.rows]

    def encode(self, name: str, **fields: int) -> list[int]:
        row = self.by_name[name]
        op = row.diagram.value
        for letter, pieces in row.diagram.fields.items():
            rest, value = row.width(letter), fields.get(letter, 0)
            for low, width in pieces:
                rest -= width
                op |= (value >> rest & (1 << width) - 1) << low
        return [op >> 16, op & 0xFFFF] if row.diagram.length == 32 else [op]

    @staticmethod
    def data(rng: random.Random) -> int:
        """An address of the data: mostly memory, sometimes a register, or a place where nothing is."""
        what = rng.random()
        if what < 0.96:
            return rng.randrange(0x100, 0x900)
        return rng.randrange(0x900, 0x10000) if what < 0.99 else rng.choice([rng.randrange(32), rng.randrange(0x5D, 0x60)])

    def pointer(self, rng: random.Random, first: int, value: int) -> list[int]:
        """Two instructions that put an address into a pair of registers."""
        both = [self.encode("ldi", d=first - 16 + i, K=value >> 8 * i & 0xFF)[0] for i in range(2)]
        rng.shuffle(both)
        return both

    def one(self, rng: random.Random, at: int) -> list[int]:
        row = rng.choices(self.rows, self.weights)[0]
        name, fields = row.name, {letter: rng.randrange(1 << row.width(letter)) for letter in row.diagram.fields}
        undefined = first(row.form, "undefined-result")  # (one-of field number number)
        while undefined and fields[str(undefined[1])] in undefined[2:]:
            fields[str(undefined[1])] = rng.randrange(32)
        before: list[int] = []
        base = re.match(r"(?:ldd?|std?)-([xyz])|(lpm)", name)
        if base and rng.random() < 0.8:
            before = self.pointer(rng, POINTERS[base[1] or "z"], rng.randrange(2 * WORDS) if base[2] else self.data(rng))
        if name in ("ijmp", "icall"):
            before = self.pointer(rng, 30, rng.randrange(WORDS))
        if name in ("jmp", "call"):
            fields["k"] = rng.randrange(WORDS)
        if name in ("rjmp", "rcall", "brbs", "brbc"):
            width = row.width("k")
            to = at + 1 + fields["k"] - (fields["k"] >> width - 1 << width)
            if not 0 <= to < WORDS:
                fields["k"] = 0
        if name in ("lds", "sts"):
            fields["k"] = self.data(rng)
        if name in ("in", "out"):
            fields["A"] = rng.choice([0x3D, 0x3E, *[0x3F] * 6])
        elif "A" in fields:
            fields["A"] = rng.randrange(3, 12)  # the three ports, which QEMU's machine does not have
        return before + self.encode(name, **fields)

    def program(self, seed: int) -> bytes:
        rng = random.Random(seed)
        words: list[int] = []
        for register in range(16, 32):
            words += self.encode("ldi", d=register - 16, K=rng.randrange(256))
        for register in range(16):
            words += self.encode("mov", d=register, r=rng.randrange(16, 32))
        words += self.encode("out", A=0x3F, r=rng.randrange(32))
        while len(words) < WORDS:
            words += self.one(rng, len(words))
        return struct.pack(f"<{WORDS}H", *words[:WORDS])

    def reaches_its_pointer(self, program: bytes, before: list[int]) -> bool:
        """Whether the instruction after this state changes a pointer and has one of the pointer's own registers as its address."""
        found = re.fullmatch(r"(?:ld|st)-([xyz])-(after|before)", self.name_at(program, before[0]))
        if not found:
            return False
        low = POINTERS[found[1]]
        address = (before[3 + low] | before[4 + low] << 8) - (found[2] == "before")
        return address in (low, low + 1)

    def changes_its_pointer_last(self, program: bytes, before: list[int], ours: list[int], other: list[int]) -> bool:
        """Whether the two states after such an instruction differ in nothing but the pointer and the register that is loaded."""
        if not self.reaches_its_pointer(program, before):
            return False
        low = POINTERS[self.name_at(program, before[0])[3]]
        may = {low, low + 1, struct.unpack_from("<H", program, 2 * (before[0] % WORDS))[0] >> 4 & 31}
        return all(x == y or n - 3 in may for n, (x, y) in enumerate(zip(ours, other)))

    def begins_a_call_again(self, program: bytes, before: list[int], other: list[int]) -> bool:
        """Whether QEMU stands before the same call once more, with one byte of the return address on the stack."""
        same = other == [before[0], before[1] - 1 & 0xFFFFFFFF, *before[2:]]
        return same and self.name_at(program, before[0]) in CALLS and self.reaches_a_register(program, before)

    def reaches_a_register(self, program: bytes, before: list[int]) -> bool:
        """Whether the instruction after this state has an address among the data where a register of the processor is."""
        name, sp = self.name_at(program, before[0]), before[1]
        found = re.fullmatch(r"(?:ldd?|std?)-([xyz])(?:-(after|before))?", name)
        if found:
            low = POINTERS[found[1]]
            op = struct.unpack_from("<H", program, 2 * (before[0] % WORDS))[0]
            more = op >> 8 & 0x20 | op >> 7 & 0x18 | op & 7 if name[2] == "d" else 0
            places = [(before[3 + low] | before[4 + low] << 8) + more - (found[2] == "before")]
        elif name in ("lds", "sts"):
            places = [struct.unpack_from("<H", program, 2 * ((before[0] + 1) % WORDS))[0]]
        else:
            places = {"push": [sp], "pop": [sp + 1], "call": [sp, sp - 1], "rcall": [sp, sp - 1], "icall": [sp, sp - 1], "ret": [sp + 1, sp + 2], "reti": [sp + 1, sp + 2]}.get(name, [])
        return any(at % (1 << 16) < 32 or 0x5D <= at % (1 << 16) < 0x60 for at in places)

    def name_at(self, program: bytes, word: int) -> str:
        """The instruction that begins at this word."""
        op = struct.unpack_from("<H", program, 2 * (word % WORDS))[0]
        return next((r.name for r in self.rows if op & r.diagram.mask >> (r.diagram.length - 16) == r.diagram.value >> (r.diagram.length - 16)), "?")


RUNNING: set[subprocess.Popen] = set()


def leave(*_) -> None:
    """End with every QEMU that this program started: one whose reader is gone runs for ever."""
    for p in list(RUNNING):
        p.kill()
    os._exit(143)


def theirs(image: Path):
    """QEMU's registers before each instruction."""
    p = subprocess.Popen([QEMU, "-M", "uno", "-display", "none", "-monitor", "none", "-serial", "none", "-accel", "tcg,one-insn-per-tb=on",
                          "-d", "cpu,nochain", "-D", "/dev/stdout", "-bios", image],
                         stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace", bufsize=1 << 20)
    RUNNING.add(p)
    clock = threading.Timer(60, p.kill)
    clock.start()
    state: list[int] = []
    skips = False
    try:
        for line in p.stdout:
            if line.startswith("PC:"):
                state = [int(line[3:], 16) >> 1]
            elif line.startswith("SP:"):
                state.append(int(line[3:], 16))
            elif line.startswith("SREG:"):
                # QEMU prints I T H S V N Z C, a `-` for 0; but N the other way round, and an `I` for C.
                bits = [c != "-" for c in line[line.index("[") + 1:line.index("]")].split()]
                bits[5] = not bits[5]
                state.append(sum(bit << 7 - i for i, bit in enumerate(bits)))
            elif line.startswith("SKIP:"):
                skips = int(line[5:], 16) != 0
            elif line.startswith("R["):
                state += [int(value, 16) for value in re.findall(r"\]:\s+([0-9a-f]{2})", line)]
                if len(state) == len(NAMES) and not skips:  # before an instruction that is skipped it stops once more
                    yield state
    finally:
        clock.cancel()
        p.kill()
        p.stdout.close()
        p.wait()
        RUNNING.discard(p)


def judge(states: Path, programs: Programs, seed: int, steps: int, work: Path, spoil: int | None = None) -> tuple[int, collections.Counter, list[str]]:
    image, count, said, seen, before, last = work / f"{seed}.bin", collections.Counter(), [], 0, None, None
    program = programs.program(seed)
    image.write_bytes(program)
    ours = subprocess.run([states, image, str(steps)], capture_output=True, text=True, check=True).stdout.splitlines()
    if spoil is not None:  # the self-test's fault: one bit of one register of one state
        ours[spoil] = ours[spoil][:-1] + f"{int(ours[spoil][-1], 16) ^ 1:x}"
    others = theirs(image)
    is_set = False  # QEMU begins with I = 1, the chip with 0: the status counts from the first write on
    for line in ours:
        if line.startswith("stopped"):
            count["ended at " + line[9:]] += 1
            break
        a, b = [int(x, 16) for x in line.split()], next(others, None)
        again = b is not None and b == last and a != b
        while b is not None and b == last and a != b:
            b = next(others, None)  # QEMU begins an instruction again if something interrupts it, and prints the state twice
        again = again and programs.reaches_a_register(program, before)  # its own way to such an address is one; the others come from this computer
        if b is None:
            said.append(f"seed {seed} step {seen}: QEMU says nothing more")
            break
        last = list(b)
        is_set = is_set or a[2] == b[2]
        if not is_set:
            b[2] = a[2]
        if a != b:
            if b[0] >= WORDS and a == [b[0] % WORDS, *b[1:]]:
                count["ended where QEMU's program counter goes on behind the memory"] += 1
                break
            at = before[0] if before else 0
            if b == [at + 1, *a[1:]] and programs.name_at(program, at) in SKIPS and programs.name_at(program, at + 1) in RUN_THOUGH_SKIPPED:
                count["ended where QEMU runs what is skipped"] += 1
                break
            if before and programs.changes_its_pointer_last(program, before, a, b):
                count["ended where an address is its own pointer"] += 1
                break
            if before and programs.begins_a_call_again(program, before, b):
                count["ended where QEMU begins a call again"] += 1
                break
            if b[1] >= 1 << 16 and a == [b[0], b[1] & 0xFFFF, *b[2:]]:
                count["ended where QEMU's stack pointer goes on below 0"] += 1
                break
            said.append(f"seed {seed} step {seen}: " + ", ".join(f"{k} ours {x:x} theirs {y:x}" for k, x, y in zip(NAMES, a, b) if x != y))
            if before:
                op = struct.unpack_from("<2H", program + program[:2], 2 * at)
                said.append(f"  after {op[0]:04x} {op[1]:04x} ({programs.name_at(program, at)}) at {at:04x}: " + " ".join(f"{x:02x}" for x in before))
            break
        if again:
            count["ended after a register was reached by its address"] += 1
            break
        before = a
        seen += 1
    others.close()
    if not said:
        image.unlink()
    return seen, count, said


def run(states: Path, first: int, count: int, steps: int, work: Path, spoil: int | None = None) -> tuple[int, int, collections.Counter]:
    programs, total, bad, counts = Programs(), 0, 0, collections.Counter()
    with ThreadPoolExecutor(3) as pool:
        for seen, c, said in pool.map(lambda seed: judge(states, programs, seed, steps, work, spoil), range(first, first + count)):
            total, bad, counts = total + seen, bad + bool(said), counts + c
            if said and spoil is None:
                print("\n".join(said), flush=True)
    return total, bad, counts


def build() -> Path:
    subprocess.run(["cargo", "build", "--quiet", "--release", "--offline", "-p", "semulith-avr", "--example", "avr_states"], cwd=ROOT, check=True)
    return Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")) / "release" / "examples" / "avr_states"


def self_test(states: Path) -> int:
    """The unchanged processor agrees, and one spoiled register is found."""
    passed = failed = 0
    with tempfile.TemporaryDirectory(dir=WORK) as work:
        for spoil, expected in ((None, 0), (100, 1)):
            _, bad, _ = run(states, 1, 1, 400, Path(work), spoil)
            passed, failed = passed + (bad == expected), failed + (bad != expected)
            if bad != expected:
                print(f"AVR-COMPARE self-test MISS: spoiled {spoil}: {bad} difference(s)")
        programs = Programs()
        for name, pointer, expected in (("ld-x-after", 26, True), ("ld-x-after", 27, True), ("ld-x-after", 28, False), ("ld-x-after", 25, False),
                                        ("st-z-before", 32, True), ("st-z-before", 31, True), ("st-z-before", 30, False), ("ldd-y", 28, False)):
            state = [0] * len(NAMES)
            state[3 + POINTERS[name[3 if name != "ldd-y" else 4]]] = pointer
            made = programs.reaches_its_pointer(struct.pack(f"<{WORDS}H", *programs.encode(name), *[0] * (WORDS - 1)), state)
            passed, failed = passed + (made == expected), failed + (made != expected)
            if made != expected:
                print(f"AVR-COMPARE self-test MISS: {name} with the address {pointer}: {made}")
        for words, place, expected in ((programs.encode("ld-x", d=0), 31, True), (programs.encode("ld-x", d=0), 32, False), (programs.encode("st-x-before", r=0), 32, True),
                                       (programs.encode("ldd-z", d=0, q=33), 0xFFFF - 1, True), (programs.encode("ldd-z", d=0, q=33), 0xFFFF - 33, False), (programs.encode("std-y", r=0, q=31), 0, True),
                                       (programs.encode("std-y", r=0, q=32), 0, False), (programs.encode("lds", d=0, k=0x5F), 0, True), (programs.encode("sts", r=0, k=0x5C), 0, False),
                                       (programs.encode("push", r=0), 31, True), (programs.encode("pop", d=0), 31, False), (programs.encode("rcall", k=0), 32, True), (programs.encode("ret"), 30, True), (programs.encode("nop"), 0, False)):
            state = [0, place, 0, *[place & 0xFF, place >> 8] * 16]
            made = programs.reaches_a_register(struct.pack(f"<{WORDS}H", *words, *[0] * (WORDS - len(words))), state)
            passed, failed = passed + (made == expected), failed + (made != expected)
            if made != expected:
                print(f"AVR-COMPARE self-test MISS: {words[0]:04x} with the address {place:04x}: {made}")
        # What such an access may leave otherwise, and what not: the register that is loaded, the pointer, and any other.
        load, state = programs.encode("ld-y-before", d=7), [0, 0x8FF, 0, *[0] * 32]
        state[3 + 28] = 29
        plain = programs.encode("ldd-y", d=7, q=0)
        for words, register, expected in ((load, 7, True), (load, 28, True), (load, 29, True), (load, 8, False), (load, 30, False), (load, -1, False), (plain, 7, False)):
            other = list(state)
            other[3 + register] ^= 1
            made = programs.changes_its_pointer_last(struct.pack(f"<{WORDS}H", *words, *[0] * (WORDS - 1)), state, state, other)
            passed, failed = passed + (made == expected), failed + (made != expected)
            if made != expected:
                print(f"AVR-COMPARE self-test MISS: {words[0]:04x} with another r{register}: {made}")
        call, push = programs.encode("rcall", k=5), programs.encode("push", r=0)
        for words, sp, other, expected in ((call, 1, [0, 0, 0], True), (call, 0, [0, 0xFFFFFFFF, 0], True), (call, 1, [6, 0, 0], False), (call, 1, [0, 1, 0], False),
                                           (call, 1, [0, 0, 1], False), (call, 0x8FF, [0, 0x8FE, 0], False), (push, 1, [0, 0, 0], False)):
            made = programs.begins_a_call_again(struct.pack(f"<{WORDS}H", *words, *[0] * (WORDS - 1)), [0, sp, 0, *[0] * 32], [*other, *[0] * 32])
            passed, failed = passed + (made == expected), failed + (made != expected)
            if made != expected:
                print(f"AVR-COMPARE self-test MISS: {words[0]:04x} with the stack at {sp:04x} and then {other}: {made}")
        # Each bit of the status, set alone, is read from QEMU's text as it is.
        for bit in range(8):
            words = programs.encode("ldi", d=0, K=1 << bit) + programs.encode("out", A=0x3F, r=16) + programs.encode("rjmp", k=0xFFF)
            image = Path(work) / "bit.bin"
            image.write_bytes(struct.pack(f"<{len(words)}H", *words))
            others = theirs(image)
            status = next(state[2] for state in others if state[0] == 2)
            others.close()
            passed, failed = passed + (status == 1 << bit), failed + (status != 1 << bit)
            if status != 1 << bit:
                print(f"AVR-COMPARE self-test MISS: status bit {bit} is read as {status:02x}")
    print(f"AVR-COMPARE --self-test: {passed} pass / {failed} fail")
    return 1 if failed else 0


def main() -> int:
    global QEMU
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--first", type=int, default=1)
    parser.add_argument("--count", type=int, default=100)
    parser.add_argument("--steps", type=int, default=3000)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    signal.signal(signal.SIGTERM, leave)
    WORK.mkdir(parents=True, exist_ok=True)
    QEMU = shutil.which("qemu-system-avr")
    if QEMU is None:
        print("AVR-COMPARE: NOT RUN — qemu-system-avr is not installed")
        return 2
    states = build()
    if args.self_test:
        return self_test(states)
    print(subprocess.run([QEMU, "--version"], capture_output=True, text=True, check=True).stdout.splitlines()[0])
    work = Path(tempfile.mkdtemp(prefix="run-", dir=WORK))  # several runs may go side by side
    total, bad, counts = run(states, args.first, args.count, args.steps, work)
    if not bad:
        shutil.rmtree(work)  # a program that made a difference stays there
    for name, n in sorted(counts.items()):
        print(f"{n:9} {name}")
    print(f"AVR-COMPARE: {args.count} program(s), {total} state(s) compared, {bad} difference(s)")
    return 1 if bad or not total else 0


QEMU = ""

if __name__ == "__main__":
    sys.exit(main())
