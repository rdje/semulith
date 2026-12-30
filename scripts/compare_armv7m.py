#!/usr/bin/env python3
"""Random programs on Semulith's Armv7-M processor and on QEMU's Cortex-M4, register by register, before every instruction (`ARM-ALL.2`).

    python3 scripts/compare_armv7m.py plain|system|float|float-system [--first N] [--count N] [--steps N]
    python3 scripts/compare_armv7m.py --self-test

`crates/semulith-armv7m/examples/grow.rs` writes a program while it runs it: it tries an instruction of the definition with random fields, and
keeps it if the processor can go on. A program so has thousands of steps, and the same seed gives the same program. `plain` has the instructions
alone; `system` adds the registers of the system, exceptions of every kind and their returns, the protection unit, both stacks and privilege.
`float` and `float-system` are the same with the floating-point unit, whose instructions are then more than half of the program.

The program then runs on QEMU's mps2-an386. All sixteen registers and the status word are compared before each step, and with the unit also FPSCR
and S0 to S31. Where they differ, both are printed, the program's file stays, and the exit status is 1.

QEMU 11.1.1 does some things otherwise than the manual, and the programs keep away from them (each is named where the grower does so): hints about
a halfword are undefined there; it does not wait at WFI and WFE; IT begins a new block inside one whose condition does not hold; LDRD and STRD
do not reach the addresses of single bits; a frame's alignment is undone even if CCR.STKALIGN is 0; HardFault and NMI can set FAULTMASK; regions
of the protection unit whose base does not fit their size are left out; a store-exclusive needs the same address and value as the load before it;
if the frame of an exception cannot be written and that fault is as urgent as the exception, the lower number begins;
after a return that is refused, the most urgent exception begins at once, not first the UsageFault;
there are two registers for the address of a fault, and not one with either mark;
the second half of an instruction at the edge of a protected region is not checked;
if a frame on the process stack speaks of an exception although the return goes to a thread, the fault's frame goes to the main stack;
if a frame does not fit the mode to which the return goes, it is written again with the rights of the other mode;
after a breakpoint that became a HardFault, HFSR has FORCED instead of DEBUGEVT; without the Thumb bit, an address that is not a multiple of 4 counts
as an unaligned access; `LDR` to the program counter from such an address, which is UNPREDICTABLE, reads it;
it stops itself at the return from an exception whose number, given by a changed frame, its machine does not have; bit 2 of CONTROL, which belongs
to the floating-point unit, can be written where the program has no such unit; in the table of coprocessor instructions, the gap 00000x is an
instruction for a coprocessor; reserved bits of the registers from 0xE000E000 are kept, and ID_MMFR0 has another value;
where a region leaves out a part of a page of 1 KiB and the processor has been in that page, everything in it is allowed; without the Thumb bit,
an address from which nothing may be fetched counts as that.

With the unit there are eight more. A new context makes all of FPSCR 0 but the bits that come from FPDSCR; the manual changes only these. S0 to S15
and FPSCR, which are UNKNOWN after they were saved at once, are 0, also if they could not be saved. A frame with these registers does not begin at a
multiple of 8 if CCR.STKALIGN is 0. The two words of a double register do not reach the addresses of single bits.
A return to a program that may not use the unit is refused before the frame is read. If the second half of a frame cannot be read, the return is
made all the same, and the fault begins behind it. Registers that wait are not saved if their program may not use the unit.
FPCCR has a bit 10, which this processor does not have, if UsageFault was switched on when registers began to wait.

What cannot be compared here: sleep, cycles, SysTick's count, lockup, and what is UNPREDICTABLE.

It needs `qemu-system-arm`, and is no part of `make check`."""
from __future__ import annotations

import argparse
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
import compare_armv6m as Thumb  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
WORK = ROOT / "target" / "armv7m-compare"
KINDS = ("plain", "system", "float", "float-system")
NAMES = [*Thumb.NAMES, "fpscr", *(f"s{i}" for i in range(32))]


class Comparison(Thumb.Comparison):
    """One kind of program. `spoil` is the self-test's fault: a register of one state, or a state that is left out."""

    def __init__(self, kind: str, steps: int, grow: Path, spoil: tuple[int, int | None] | None = None) -> None:
        self.kind, self.steps, self.grow, self.spoil, self.qemu = kind, steps, grow, spoil, "mps2-an386"

    def program(self, seed: int, image: Path) -> list[tuple[list[int], str, str]]:
        """The states of our processor, each with the mark of a state from which no instruction runs and with the next two halfwords."""
        text = subprocess.run([self.grow, str(seed), str(self.steps), self.kind, image], capture_output=True, text=True, check=True).stdout
        states = []
        for line in text.splitlines():
            words = line.lstrip("~? ").split()
            code = words.pop(17)
            states.append(([int(x, 16) for x in words], code, line[0] if line[0] in "~?" else ""))
        if self.spoil is not None:
            at, register = self.spoil
            if register is None:
                del states[at]
            else:
                states[at][0][register] ^= 1
        return states

    def theirs(self, image: Path):
        """QEMU's registers before each instruction, with those of the floating-point unit."""
        p = subprocess.Popen([Thumb.QEMU, "-M", self.qemu, "-display", "none", "-monitor", "none", "-serial", "none", "-accel", "tcg,one-insn-per-tb=on",
                              "-d", "cpu,fpu,nochain", "-D", "/dev/stdout", "-kernel", image],
                             stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace", bufsize=1 << 20)
        Thumb.RUNNING.add(p)
        clock = threading.Timer(90, p.kill)  # a processor that sleeps says nothing more
        clock.start()
        now: dict[str, int] = {}
        try:
            for line in p.stdout:
                now.update((name, int(value, 16)) for name, value in re.findall(r"\b([Rs]\d\d|XPSR)=([0-9a-f]{8})", line))
                last = re.match(r"FPSCR: ([0-9a-f]{8})", line)
                if last and len(now) == 16 + 1 + 32:
                    state = [now[f"R{i:02}"] for i in range(16)] + [now["XPSR"], int(last[1], 16)] + [now[f"s{i:02}"] for i in range(32)]
                    yield state if self.kind.startswith("float") else state[:17]
        finally:
            clock.cancel()
            p.kill()
            p.stdout.close()
            p.wait()
            Thumb.RUNNING.discard(p)

    def judge(self, seed: int, work: Path) -> tuple[int, int, list[str]]:
        """How many states were compared, how often another exception ran, and what is said of a difference."""
        image = work / f"{self.kind}{seed}.bin"
        ours, others = self.program(seed, image), self.theirs(image)
        compared, begun, number, held, last, said = 0, 0, 0, None, None, []
        for i, (state, code, mark) in enumerate(ours):
            other, held = held or next(others, None), None
            while other is not None and other == last and other != state:
                other = next(others, None)  # QEMU left a block before its first instruction and prints the state again
            if other is None:
                said = [f"seed {seed}: QEMU ended at state {i} of {len(ours)}, pc {state[15]:08x}"]
                break
            # The flags are UNKNOWN after a reset. Where an instruction is fetched without the Thumb bit, QEMU forgets the IT block.
            if state != other and not (state[:16] == other[:16] and (i == 0 or mark)):
                if mark:  # QEMU does not always show a state from which no instruction runs: this is our next one
                    held = other
                    continue
                differ = ", ".join(f"{n} ours {x:08x} theirs {y:08x}" for n, x, y in zip(NAMES, state, other) if x != y)
                said = [f"seed {seed} state {i} of {len(ours)}: {differ}"]
                said += [f"  {c} at {s[15]:08x}: " + " ".join(f"{x:08x}" for x in s) for s, c, _ in ours[max(0, i - 3):i]]
                break
            now = state[16] & 0x1FF
            begun += now not in (0, number)  # a return into another exception counts too
            last, number, compared = other, now, compared + 1
        others.close()
        if not said:
            image.unlink()
        return compared, begun, said

    def run(self, first: int, count: int, work: Path) -> tuple[int, int, int]:
        total = exceptions = bad = 0
        with ThreadPoolExecutor(3) as pool:
            for compared, begun, said in pool.map(lambda seed: self.judge(seed, work), range(first, first + count)):
                total, exceptions, bad = total + compared, exceptions + begun, bad + bool(said)
                if said and self.spoil is None:
                    print("\n".join(said), flush=True)
        return total, exceptions, bad


def build() -> Path:
    subprocess.run(["cargo", "build", "--quiet", "--release", "--offline", "--locked", "-p", "semulith-armv7m", "--example", "grow"], cwd=ROOT, check=True)
    return Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")) / "release" / "examples" / "grow"


def self_test(grow: Path) -> int:
    """The unchanged processor agrees; one spoiled register, one spoiled flag and one missing state are found, in each kind of program."""
    passed = failed = 0
    with tempfile.TemporaryDirectory(dir=WORK) as work:
        for kind in KINDS:
            # A program ends where no instruction fits: the first one that is long enough.
            seed = next(n for n in range(1, 100) if len(Comparison(kind, 2000, grow).program(n, Path(work) / "first.bin")) > 400)
            more = (((300, 17), 1), ((300, 49), 1)) if kind.startswith("float") else ()
            for spoil, expected in ((None, 0), ((300, 4), 1), ((300, 16), 1), ((300, None), 1), *more):
                _, _, bad = Comparison(kind, 2000, grow, spoil).run(seed, 1, Path(work))
                passed, failed = passed + (bad == expected), failed + (bad != expected)
                if bad != expected:
                    print(f"ARMV7M-COMPARE self-test MISS: {kind}, spoiled {spoil}: {bad} difference(s)")
    print(f"ARMV7M-COMPARE --self-test: {passed} pass / {failed} fail")
    return 1 if failed else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("kind", nargs="?", choices=KINDS)
    parser.add_argument("--first", type=int, default=1)
    parser.add_argument("--count", type=int, default=100)
    parser.add_argument("--steps", type=int, default=20000)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if not args.kind and not args.self_test:
        parser.error("say " + ", ".join(KINDS) + " or --self-test")
    signal.signal(signal.SIGTERM, Thumb.leave)
    WORK.mkdir(parents=True, exist_ok=True)
    Thumb.QEMU = shutil.which("qemu-system-arm")
    if Thumb.QEMU is None:
        print("ARMV7M-COMPARE: NOT RUN — qemu-system-arm is not installed")
        return 2
    grow = build()
    if args.self_test:
        return self_test(grow)
    print(subprocess.run([Thumb.QEMU, "--version"], capture_output=True, text=True, check=True).stdout.splitlines()[0])
    work = Path(tempfile.mkdtemp(prefix=args.kind + "-", dir=WORK))  # several runs may go side by side
    total, exceptions, bad = Comparison(args.kind, args.steps, grow).run(args.first, args.count, work)
    if not bad:
        shutil.rmtree(work)  # a program that made a difference stays there
    print(f"ARMV7M-COMPARE {args.kind}: {args.count} program(s), {total} state(s) compared, {exceptions} change(s) to an exception, {bad} difference(s)")
    return 1 if bad or not total else 0


if __name__ == "__main__":
    sys.exit(main())
