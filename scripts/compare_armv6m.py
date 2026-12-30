#!/usr/bin/env python3
"""Random programs on Semulith's Armv6-M processor and on QEMU, register by register, before every instruction (`MCU-RP2040.1`).

    python3 scripts/compare_armv6m.py plain|m0|m3 [--first N] [--count N] [--steps N]
    python3 scripts/compare_armv6m.py --self-test

`plain` runs instructions on QEMU's micro:bit (a Cortex-M0); `m0` adds exceptions, priorities and both stacks; `m3` runs those on QEMU's
mps2-an385, whose Cortex-M3 has the levels of privilege, the protection unit and the movable table that a Cortex-M0+ may have.

A program is compared until the first difference. QEMU's processors have things that Armv6-M has not (`CBZ`, a Q flag, more registers). A
difference that comes from one of them is counted under its name, and the name is given by the instruction and by what our processor did with
it, never by the difference alone. Every other difference is printed, and the exit status is 1. What cannot be compared here: sleep (QEMU goes
on), cycles, SysTick's count, and the lockup, at which QEMU stops.

It needs `qemu-system-arm` and the pinned clang of `scripts/riscv_toolchain.py`. It is no part of `make check`."""
from __future__ import annotations

import argparse
import collections
import os
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import riscv_toolchain  # noqa: E402
from armv6m_programs import Definition, Programs  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
WORK = ROOT / "target" / "armv6m-compare"
IT_BITS = 0x0600FC00
NAMES = [f"r{i}" for i in range(16)] + ["xpsr"]
Q_FLAG = 1 << 27
# QEMU's machine, the size of its memory at 0 and at 0x2000_0000.
MACHINES = {"m0": ("microbit", 256 << 10, 16 << 10), "m3": ("mps2-an385", 4 << 20, 4 << 20)}
FAULT_READS_STATUS = 0x69C1  # LDR r1, [r0, #28] in the programs' fault handler


def access(r: list[int], op: int) -> tuple[int, int, int] | None:
    """The addresses of the first and the last unit of a load or a store with a base register, and the size of a unit."""
    h = op >> 16
    base, imm = r[h >> 3 & 7], h >> 6 & 31
    if h >> 12 == 5:
        at, size = base + r[h >> 6 & 7], (4, 2, 1, 1, 4, 2, 1, 2)[h >> 9 & 7]
    elif h >> 12 in (6, 7, 8):
        size = {6: 4, 7: 1, 8: 2}[h >> 12]
        at = base + size * imm
    elif h >> 12 == 12:
        at, size = r[h >> 8 & 7], 4
    else:
        return None
    last = at + 4 * ((h & 0xFF).bit_count() - 1) if h >> 12 == 12 else at
    return at & 0xFFFFFFFF, last & 0xFFFFFFFF, size


def only_m3(first: int, last: int) -> bool:
    """Whether one of these words is a register of the private bus that Armv6-M does not have."""
    return last >> 20 == 0xE00 and any(at >> 12 != 0xE000E or at & 0xFFF < 0x10 or 0x300 <= at & 0xFFF < 0x3F0 or 0xD24 <= at & 0xFFF < 0xD90 or at & 0xFFF >= 0xDA4
                                       for at in range(first, last + 1, 4))


def stores(op: int) -> bool:
    half = op >> 16
    return half >> 12 == 5 and half >> 9 & 7 < 3 or half >> 11 in (0b01100, 0b01110, 0b10000, 0b11000)


def fine_priority(before: list[int], op: int) -> bool:
    """Whether a store of words gives a priority more than the two bits that Armv6-M keeps of it."""
    first, last, size = access(before, op) or (0, 0, 0)
    half = op >> 16
    names = [i for i in range(8) if half & 1 << i] if half >> 11 == 0b11000 else [half >> 8 & 7 if half >> 11 == 0b10010 else half & 7]
    return size == 4 and stores(op) and any((0xE000E400 <= at < 0xE000E4F0 or 0xE000ED18 <= at < 0xE000ED24) and before[i] & ~0xC0C0C0C0
                                            for at, i in zip(range(first, last + 1, 4), names))


def wide_branch(op: int) -> bool:
    """`B.W`, which Armv6-M does not have."""
    return op >> 27 == 0b11110 and (op & 0xD000 == 0x9000 or op & 0xD000 == 0x8000 and op >> 23 & 7 != 7)


def wide_store(op: int) -> bool:
    """`STM.W`, `STRD`, `STR.W` and their like, which Armv6-M does not have."""
    return (op >> 25 == 0b1110100 or op >> 24 == 0xF8) and not op >> 20 & 1


RUNNING: set[subprocess.Popen] = set()


def leave(*_) -> None:
    """End with every QEMU that this program started: one whose reader is gone runs for ever."""
    for p in list(RUNNING):
        p.kill()
    os._exit(143)


class Comparison:
    def __init__(self, kind: str, steps: int, states: Path, spoil: int | None = None) -> None:
        self.system, self.machine = kind != "plain", "m3" if kind == "m3" else "m0"
        self.qemu, self.low, self.high = MACHINES[self.machine]
        self.kind, self.steps, self.states, self.spoil = kind, steps, states, spoil
        self.definition = Definition()
        self.programs, self.lock = Programs(self.definition), threading.Lock()

    def image(self, seed: int, work: Path) -> Path:
        with self.lock:
            text = self.programs.program(seed, 60 if self.system else 200, self.machine, self.system)
        image, built = work / f"{seed}.bin", work / f"{seed}.o"
        # The program begins at 0, so what the assembler leaves in the object is right without a linker.
        subprocess.run([CLANG, "--target=thumbv6m-none-eabi", "-c", "-x", "assembler", "-", "-o", built], input=text, text=True, check=True)
        subprocess.run([Path(CLANG).parent / "llvm-objcopy", "-O", "binary", "-j", ".text", built, image], check=True)
        return image

    def theirs(self, image: Path):
        """QEMU's registers before each instruction."""
        p = subprocess.Popen([QEMU, "-M", self.qemu, "-display", "none", "-monitor", "none", "-serial", "none", "-accel", "tcg,one-insn-per-tb=on",
                              "-d", "cpu,nochain", "-D", "/dev/stdout", "-kernel", image],
                             stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace", bufsize=1 << 20)
        RUNNING.add(p)
        clock = threading.Timer(30, p.kill)  # a processor that sleeps says nothing more
        clock.start()
        regs: dict[int, int] = {}
        try:
            for line in p.stdout:
                for name, v in re.findall(r"R(\d\d)=([0-9a-f]{8})", line):
                    regs[int(name)] = int(v, 16)
                m = re.match(r"XPSR=([0-9a-f]{8})", line)
                if m and len(regs) == 16:
                    yield [regs[i] for i in range(16)] + [int(m[1], 16)]
        finally:
            clock.cancel()
            p.kill()
            p.stdout.close()
            p.wait()
            RUNNING.discard(p)

    def name_of(self, before: list[int], op: int, a: list[int], b: list[int], frame: int, interrupted: set[int]) -> str | None:
        """What QEMU has beyond Armv6-M, if the instruction `op` in the state `before` met one: `a` is our state after it, `b` QEMU's.
        `interrupted` are the exceptions whose programs were interrupted so far: a return to one of these may be right."""
        first, at, size = access(before, op) or (None, None, 0)
        half, m3 = op >> 16, self.machine == "m3"
        if at is not None and first <= 0xE000ED04 <= at and all(x == y or y == x | 1 << 11 for x, y in zip(a, b)):
            return "has RETTOBASE in ICSR"
        if m3 and at is not None and (self.low <= at < 0x20000000 or 0x20000000 + self.high <= at < 0x70000000) or m3 and self.low <= before[15] < 0x20000000:
            return "has more memory and devices"
        if not m3 and at is not None and at >> 28 in (4, 5, 15) and a[15] == b[15]:
            return "has more memory and devices"
        if m3 and at is not None and only_m3(first, at):
            return "has more system registers"
        if half == FAULT_READS_STATUS and all(x == y or i == 1 and (x ^ y) & ~0x0E00FDC0 == 0 for i, (x, y) in enumerate(zip(a, b))):
            return "has more bits of a frame's status word"
        if before[16] & 63 and not a[16] & 63 and b[16] & 63 == 3 and frame & 0x1C0:
            return "has nine bits of an exception number"
        if m3 and a[13] % 8 == 0 and b == [*a[:13], a[13] + 4, *a[14:]] and a[16] & 63 not in (0, before[16] & 63):
            return "has a switch for the alignment of a frame"
        if frame & IT_BITS and b == [*before[:16], before[16] | frame & IT_BITS]:
            return "keeps the IT bits of a frame's status word"
        if a[16] & 63 != 3:
            return None
        if (half >> 7 == 0b010001110 or half >> 8 == 0xBD) and a[14] >> 28 == 0xF and a[14] | 0xF != 0xFFFFFFFF:
            return "accepts a return value whose reserved bits are not all 1"
        listed = {i for i in range(8) if half & 1 << i} if half >> 11 == 0b11001 or half >> 9 == 0b1011110 else set()
        if listed and all(x == y or i in listed and x == before[i] for i, (x, y) in enumerate(zip(a, b))):
            return "keeps what an instruction loaded before it failed"
        if a[14] == 0xFFFFFFFD and b == [*a[:13], a[13] - 0x20 & ~4, *a[14:]] and frame & 0x1FF:
            return "has the other stack for a frame that does not fit its return"
        number = frame & 0x1FF  # an exception that returns is not active any more, so it cannot be the one that goes on
        if a[14] == 0xFFFFFFF1 and number and number == b[16] & 0x1FF and (number == before[16] & 63 or number not in interrupted):
            return "returns to an exception that is not active"
        what = self.definition.meaning(op)
        if m3 and what == "none" and op >> 27 in (0b11101, 0b11110, 0b11111):
            return "has 32-bit instructions"
        if at is not None and at >> 20 == 0xE00 and size < 4:
            return "has less than a word at the private bus"
        if before[15] >> 29 in (2, 5, 6, 7):
            return "has programs where the default map forbids them"
        if what == "none" and half & 0xF500 == 0xB100:
            return "has CBZ and CBNZ"
        if what == "none" and half >> 8 == 0xBF:
            return "has IT"
        return "has a meaning for an UNPREDICTABLE encoding" if what == "open" else None

    def judge(self, seed: int, work: Path) -> tuple[int, collections.Counter, list[str]]:
        image, count, said = self.image(seed, work), collections.Counter(), []
        ours = subprocess.run([self.states, image, str(self.steps), self.machine], capture_output=True, text=True, check=True).stdout.splitlines()
        if self.spoil is not None:  # the self-test's fault: one register of one state
            ours[self.spoil] = f"{int(ours[self.spoil][:8], 16) ^ 1:08x}" + ours[self.spoil][8:]
        others = self.theirs(image)
        before, last, held, op, steps, flags, frame = None, None, None, 0, 0, False, 0
        seen, interrupted = None, set()
        for i, line in enumerate(ours):
            if line[0] == "#":  # the status word of a return's frame
                frame = int(line[2:], 16)
                continue
            if line.startswith(("stopped", "cycles")):
                break
            waits = line[0] == "~"  # an exception begins from this state, and QEMU prints it only sometimes
            a = [int(x, 16) for x in line.lstrip("~ ").split()]
            now = a.pop()
            if seen and seen[16] & 63 not in (0, a[16] & 63) and a[13] == seen[13] - 0x20 & ~4:
                interrupted.add(seen[16] & 63)
            seen = a
            b, held = held or next(others, None), None
            if b is not None and b != a and b == last:
                b = next(others, None)  # QEMU left a block before its first instruction and prints the state again
            if b is None:
                break
            if b[16] & Q_FLAG and not a[16] & Q_FLAG:
                b = [*b[:16], b[16] & ~Q_FLAG]
                count["QEMU has a Q flag"] += 1
            same = a == b
            if not flags:  # the manual leaves them open at the reset: they count from the moment when they are the same
                flags, same = a[16] == b[16], a[:16] == b[:16]
            if not same:
                fetches = a[16] >> 24 & 1 and (a[15] < self.low or 0 <= a[15] - 0x20000000 < self.high)
                after = next((x for x in ours[i + 1:i + 3] if x[0] != "#"), "")  # a return's note may stand between
                forbidden = b[16] & 63 == 3 and after.split()[:17] == [f"{x:08x}" for x in b]
                if waits or not fetches or forbidden:  # QEMU has taken the exception already: its state is our next one
                    held = b
                    if not waits:
                        before, op = a, now
                    continue
                name = before and self.name_of(before, op, a, b, frame, interrupted)
                if name:
                    count[f"QEMU {name}"] += 1
                else:
                    said.append(f"seed {seed} step {steps}: " + ", ".join(f"{k} ours {x:08x} theirs {y:08x}" for k, x, y in zip(NAMES, a, b) if x != y))
                    if before:
                        said.append(f"  after {op:08x} ({self.definition.meaning(op)}) at {before[15]:08x}: " + " ".join(f"{x:08x}" for x in before))
                break
            if before and a[16] & 63 and a[16] & 63 != before[16] & 63:
                count["exceptions"] += 1
            reach = access(a, now)
            if self.machine == "m3" and reach and stores(now) and only_m3(*reach[:2]):  # what it does may show much later
                count["QEMU has more system registers"] += 1
                break
            if self.machine == "m3" and fine_priority(a, now):
                count["QEMU has more bits of a priority"] += 1
                break
            if self.machine == "m3" and (wide_branch(now) or wide_store(now)) and self.definition.meaning(now) == "none":
                count["QEMU has 32-bit instructions"] += 1  # a fault at the target shows only in the frame, and what is stored much later
                break
            last, before, op = b, a, now
            steps += 1
        others.close()
        if not said:
            image.unlink()
            image.with_suffix(".o").unlink()
        return steps, count, said

    def run(self, first: int, count: int, work: Path) -> tuple[int, int, collections.Counter]:
        total, bad, counts = 0, 0, collections.Counter()
        with ThreadPoolExecutor(3) as pool:
            for steps, c, said in pool.map(lambda seed: self.judge(seed, work), range(first, first + count)):
                total, bad, counts = total + steps, bad + bool(said), counts + c
                if said and self.spoil is None:
                    print("\n".join(said), flush=True)
        return total, bad, counts


def build() -> Path:
    subprocess.run(["cargo", "build", "--quiet", "--release", "--offline", "--locked", "-p", "semulith-armv6m", "--example", "states"], cwd=ROOT, check=True)
    return Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")) / "release" / "examples" / "states"


def self_test(states: Path) -> int:
    """The unchanged processor agrees, and one spoiled register is found, in each kind of program."""
    passed = failed = 0
    with tempfile.TemporaryDirectory(dir=WORK) as work:
        for kind in ("plain", "m0", "m3"):
            for spoil, expected in ((None, 0), (9, 1)):
                _, bad, _ = Comparison(kind, 400, states, spoil).run(1, 1, Path(work))
                passed, failed = passed + (bad == expected), failed + (bad != expected)
                if bad != expected:
                    print(f"ARMV6M-COMPARE self-test MISS: {kind}, spoiled {spoil}: {bad} difference(s)")
        # Stores of the Cortex-M3 with 32 bits, and loads and a branch beside them.
        for op, expected in ((0xE9033EF2, True), (0xF8C10000, True), (0xE9133EF2, False), (0xF8D10000, False), (0xF000B800, False)):
            passed, failed = passed + (wide_store(op) == expected), failed + (wide_store(op) != expected)
            if wide_store(op) != expected:
                print(f"ARMV6M-COMPARE self-test MISS: {op:08x} is taken for {'no' if expected else 'a'} store")
        # A return to a frame whose status word has IT bits and no T bit: QEMU shows the bits once, and then the same HardFault.
        before, fault = [*range(16), 0xE0000000], [*range(14), 0xFFFFFFFD, 0x2612, 0xE1000003]
        for kind in ("m0", "m3"):
            for frame, theirs, expected in ((0xE000E200, 0xE000E000, True), (0xE0000200, 0xE000E000, False), (0xE000E200, 0xE000C000, False),
                                            (0xE0000200, 0xE0000000, False)):
                name = Comparison(kind, 0, states).name_of(before, 0, fault, [*before[:16], theirs], frame, set())
                good = (name == "keeps the IT bits of a frame's status word") == expected
                passed, failed = passed + good, failed + (not good)
                if not good:
                    print(f"ARMV6M-COMPARE self-test MISS: {kind}, frame {frame:08x}, shown {theirs:08x}: {name}")
    print(f"ARMV6M-COMPARE --self-test: {passed} pass / {failed} fail")
    return 1 if failed else 0


def main() -> int:
    global CLANG, QEMU
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("kind", nargs="?", choices=("plain", "m0", "m3"))
    parser.add_argument("--first", type=int, default=1)
    parser.add_argument("--count", type=int, default=100)
    parser.add_argument("--steps", type=int, default=3000)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if not args.kind and not args.self_test:
        parser.error("say plain, m0, m3 or --self-test")
    signal.signal(signal.SIGTERM, leave)
    WORK.mkdir(parents=True, exist_ok=True)
    QEMU = shutil.which("qemu-system-arm")
    if QEMU is None:
        print("ARMV6M-COMPARE: NOT RUN — qemu-system-arm is not installed")
        return 2
    try:
        CLANG = riscv_toolchain.select(WORK).clang
    except riscv_toolchain.Refusal as error:
        print(f"ARMV6M-COMPARE: NOT RUN — {error}")
        return 2
    states = build()
    if args.self_test:
        return self_test(states)
    print(subprocess.run([QEMU, "--version"], capture_output=True, text=True, check=True).stdout.splitlines()[0])
    work = Path(tempfile.mkdtemp(prefix=args.kind + "-", dir=WORK))  # several runs may go side by side
    total, bad, counts = Comparison(args.kind, args.steps, states).run(args.first, args.count, work)
    if not bad:
        shutil.rmtree(work)  # a program that made a difference stays there
    for name, n in sorted(counts.items()):
        print(f"{n:9} {name}")
    print(f"ARMV6M-COMPARE {args.kind}: {args.count} program(s), {total} state(s) compared, {bad} difference(s)")
    return 1 if bad or not total else 0


CLANG = QEMU = ""

if __name__ == "__main__":
    sys.exit(main())
