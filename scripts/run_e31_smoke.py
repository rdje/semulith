#!/usr/bin/env python3
"""Run the guests of `e31-lab-v0` on the two reference simulators and compare them with their records (MCU-FE310.1).

The records say what the specification asks for (scripts/derive_e31_expectations.py), and the engine is judged by them at
every commit. This command asks two programs that others wrote: Sail, the architecture's formal model, and Spike. Each
guest runs on both, set up as the unit is, and at each step the registers that change are compared with the record.

It needs the reference binaries under target/refs/ (scripts/fetch_references.sh) and is therefore no commit gate.
A difference is a finding unless DIFFERENCES names it with the reason; a named one that does not occur is a finding too.

usage: run_e31_smoke.py [GUEST …]     exit: 0 all as recorded, 1 a finding, 2 it cannot run
"""
from __future__ import annotations

import re
import struct
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
import dossier_sexp as D                                     # noqa: E402
import sail_settings                                         # noqa: E402
from riscv_asm_zc import Assembler                           # noqa: E402

SAIL, SPIKE = ROOT / "target/refs/sail-riscv-Mac-arm64/bin/sail_riscv_sim", ROOT / "target/refs/spike-build/spike"
SAIL_STEP = re.compile(r"^\[(\d+)\]\s+\[\w+\]:\s+0x([0-9A-Fa-f]+)")
SAIL_WRITE = re.compile(r"^x(\d+)\s+<-\s+0x([0-9A-Fa-f]+)")
SPIKE_LINE = re.compile(r"^core\s+0:\s+(?:(\d)\s+)?0x([0-9a-f]+)\s+\(0x([0-9a-f]+)\)(.*)$")

BOOT = "Spike executes five instructions of its own before the guest, and counts them"
# (guest, simulator): the instruction whose result differs, and why that is right
DIFFERENCES: dict[tuple[str, str], dict[str, str]] = {
    ("csr-counters", "spike"): {"csrrs x5, mcycle, x0": BOOT, "csrrs x6, minstret, x0": BOOT, "csrrs x5, cycle, x0": BOOT, "csrrs x6, instret, x0": BOOT},
    ("csr-absent", "spike"): {"csrrs x5, cycle, x0": BOOT, "csrrs x6, minstret, x0": BOOT},
    ("csr-forms", "spike"): {"csrrw x9, mcounteren, x0": "Spike counts no events, so it has no permission bits for them, and it has one for the time",
                             "csrrs x8, marchid, x0": "D-IDENTITY-ZERO: the chip's number is not known, and Spike gives its own",
                             "csrrs x8, mimpid, x0": "the write of the row before: Spike's marchid was there"},
    ("mix-edge", "spike"): {"csrrs x25, instret, x0": BOOT},
    ("mode-handler", "spike"): {"csrrci x8, mtvec, 1": "D-TRAP-VECTOR: Spike lets a table of handlers stand at any multiple of 4",
                                "csrrs x9, mtvec, x0": "the same address, read back"},
    ("mode-counters", "spike"): {"csrrs x6, cycle, x0": BOOT, "csrrs x7, instret, x0": BOOT},
}
# A guest that shows where this hart differs from the simulator by the chip's manual or by a declared choice: its course is another one there.
CHOICES = "the declared choices of D-SETTLED, D-ISA, D-PMP and D-TRAP-VECTOR"
OTHERS = "D-PRIV-REVISION, D-NO-DEBUG, D-NO-TIME-CSR: the simulators have these registers"
EVENTS = "the chip's event counters have 40 bits (SIFIVE-FE310-G002 §3.8); Sail's have 64, and Spike's count nothing and hold nothing"
APART: dict[tuple[str, str], str] = {
    ("csr-choices", "sail"): CHOICES, ("csr-choices", "spike"): CHOICES,
    ("csr-outside", "sail"): OTHERS, ("csr-outside", "spike"): OTHERS,
    ("csr-events", "sail"): EVENTS, ("csr-events", "spike"): EVENTS,
    ("csr-cycle", "sail"): "D-COUNTERS: here a write takes the place of the instruction's own tick; Sail's clock ticks after the write",
    ("mode-wait", "spike"): "D-WFI: the architecture leaves it open whether user mode has the instruction, and Spike gives it",
}


@dataclass(frozen=True)
class Comparison:
    """A 32-bit unit, how Spike is told what it is, and where the simulators differ from it by a decision."""

    name: str                                                 # of the script that runs it
    unit: str
    spike: tuple[str, ...]
    differences: dict[tuple[str, str], dict[str, str]]
    apart: dict[tuple[str, str], str]
    trap_value: str = "after a breakpoint"                    # where a read of mtval gives zero here, and on Spike more: there, or "always"


E31 = Comparison("run_e31_smoke", "e31-lab-v0", ("--isa=rv32imac_zicntr_zihpm", "--priv=mu", "--pmpregions=8"), DIFFERENCES, APART)


def elf32(image: bytes, entry: int) -> bytes:
    """An executable with one segment: the guest's bytes at its entry, and zeros up to 64 KiB."""
    ident = b"\x7fELF\x01\x01\x01" + bytes(9)
    header = ident + struct.pack("<HHIIIIIHHHHHH", 2, 243, 1, entry, 52, 84, 1, 52, 32, 1, 40, 1, 0)
    # Spike's loader wants a table of sections and their names: one section, whose own name is the empty string
    names = struct.pack("<IIIIIIIIII", 0, 3, 0, 0, 9, 1, 0, 0, 1, 0)
    return header + struct.pack("<IIIIIIII", 1, 124, entry, entry, len(image), 0x1_0000, 7, 4) + names + image


def changes(writes: list[list[tuple[int, int]]]) -> list[list[tuple[int, int]]]:
    """What each step changed, from what it wrote: a register that is written its own value does not change."""
    x, out = [0] * 32, []
    for step in writes:
        new = [(r, v & 0xFFFF_FFFF) for r, v in step if r and x[r] != v & 0xFFFF_FFFF]
        for r, v in new:
            x[r] = v
        out.append(sorted(new))
    return out


def without_trap_values(trace: list[tuple[int, list[tuple[int, int]]]], steps: list[dict]) -> int:
    """Spike says in mtval what caused a trap, and this unit's mtval is fixed at zero (D-TVAL). Where a handler reads the register, and only there, what
    Spike read becomes zero in the trace. Returns how often."""
    found = 0
    for n, step in enumerate(steps[:len(trace)]):
        if step["insn"].startswith("csrrs ") and step["insn"].endswith(", 0x343, x0"):
            pc, writes = trace[n]
            found += any(v for _, v in writes)
            trace[n] = pc, [(r, 0) for r, _ in writes]
    return found


def without_breakpoints(trace: list[tuple[int, list[tuple[int, int]]]], steps: list[dict]) -> int:
    """Spike puts the address of an EBREAK in mtval, as versions since 1.12 allow; 1.10 asks for zero (D-PRIV-REVISION). Where a
    handler reads the register after one, and only there, that address becomes zero in the trace. Returns how often."""
    at, found = None, 0
    for n, step in enumerate(steps[:len(trace)]):
        if "to the handler with mcause" in step["derivation"]:
            at = trace[n][0] if "with mcause 3" in step["derivation"] else None
        elif ", mtval, " in step["insn"] and at is not None:
            pc, writes = trace[n]
            found += sum(v == at for _, v in writes)
            trace[n] = pc, [(r, 0 if v == at else v) for r, v in writes]
    return found


ZEROES = {"after a breakpoint": without_breakpoints, "always": without_trap_values}


def on_sail(elf: Path, config: Path, steps: int) -> list[tuple[int, list[tuple[int, int]]]]:
    trace = elf.with_suffix(".sail")
    subprocess.run([str(SAIL), "--rv32", "--config-override", str(config), "--inst-limit", str(steps), "--trace-instr", "--trace-reg",
                    "--trace-output", str(trace), str(elf)], capture_output=True, text=True)
    out: list[tuple[int, list[tuple[int, int]]]] = []
    for line in map(str.strip, trace.read_text(encoding="utf-8").splitlines()):
        if m := SAIL_STEP.match(line):
            while len(out) < int(m[1]):                       # a fetch that faults has a number and no line of its own
                out.append((-1, []))
            out.append((int(m[2], 16), []))
        elif (m := SAIL_WRITE.match(line)) and out:
            out[-1][1].append((int(m[1]), int(m[2], 16)))
    return out


def on_spike(options: tuple[str, ...], elf: Path, entry: int, steps: int, traps: int) -> list[tuple[int, list[tuple[int, int]]]]:
    trace = elf.with_suffix(".spike")
    budget = steps + 5000 * (traps + 1)                       # Spike counts in rounds of 5000, and a trap ends one
    subprocess.run([str(SPIKE), *options, "-l", "--log-commits", f"--log={trace}",
                    f"--instructions={budget}", str(elf)], capture_output=True, text=True)
    out: list[tuple[int, list[tuple[int, int]]]] = []
    for line in trace.read_text(encoding="utf-8").splitlines():
        if m := SPIKE_LINE.match(line):
            if m[1] is None:
                out.append((int(m[2], 16), []))
            elif out:
                out[-1][1].extend((int(r), int(v, 16)) for r, v in re.findall(r"\bx(\d+)\s+0x([0-9a-f]+)", m[4]))
        elif "exception trap_instruction_access_fault" in line:
            out.append((-1, []))
    while out and out[0][0] != entry:
        out.pop(0)
    return out


def main(names: list[str], of: Comparison = E31) -> int:
    unit, out = ROOT / "profiles" / of.unit, ROOT / "target/refs" / f"guests-{of.unit.removesuffix('-lab-v0')}"
    for tool in (SAIL, SPIKE):
        if not tool.is_file():
            print(f"{of.name}: {tool.relative_to(ROOT)} is missing: scripts/fetch_references.sh makes it", file=sys.stderr)
            return 2
    out.mkdir(parents=True, exist_ok=True)
    try:
        config, _ = sail_settings.materialize(of.unit)
    except sail_settings.Refused as why:
        print(f"{of.name}: {why}", file=sys.stderr)
        return 2
    asm, findings, seen = Assembler(unit / "encoding.sexp"), 0, set()
    show = lambda w: ", ".join(f"x{r}={v:#x}" for r, v in w) or "nothing"
    order = (unit / "guests/run-order.txt").read_text(encoding="utf-8").split()
    if unknown := sorted(set(names) - set(order)):
        print(f"{of.name}: no such guest: {', '.join(unknown)}", file=sys.stderr)
        return 2
    order = [n for n in order if not names or n in names]
    for name in order:
        record = D.load_expectations(unit / "guests" / f"{name}.expected.sexp")
        entry, steps = int(record["entry"], 16), record["instructions"]
        units = asm.assemble_units((unit / "guests" / f"{name}.s").read_text(encoding="utf-8").splitlines(), base=entry)
        elf = out / f"{name}.elf"
        elf.write_bytes(elf32(b"".join(u.value.to_bytes(u.length, "little") for u in units), entry))
        wanted = [sorted((int(r[1:]), int(v, 16)) for r, v in (s.get("writes") or {}).items()) for s in record["step"]]
        traps = sum("to the handler with mcause" in s["derivation"] for s in record["step"])
        said = []
        for who, trace in (("sail", on_sail(elf, config, steps)), ("spike", on_spike(of.spike, elf, entry, steps, traps))):
            breaks = ZEROES[of.trap_value](trace, record["step"]) if who == "spike" else 0
            got = changes([w for _, w in trace[:steps]])
            named, unnamed = of.differences.get((name, who), {}), []
            for n in range(steps):
                if n >= len(got) or got[n] != wanted[n]:
                    insn = record["step"][n]["insn"]
                    if insn in named:
                        seen.add((name, who, insn))
                        continue
                    unnamed.append(f"step {n} ({insn}): {show(got[n]) if n < len(got) else 'no such step'}, and the record has {show(wanted[n])}")
            if (name, who) in of.apart:
                findings += not unnamed
                said.append(f"{who} goes its own way, as named" if unnamed else f"FINDING {who} was expected to go its own way")
                continue
            findings += len(unnamed)
            said.append(f"{who} FINDING {len(unnamed)}: {' | '.join(unnamed[:4])}" if unnamed else f"{who} agrees" + (f" but for {len(named)} named" if named else "")
                        + (f" and the value in mtval at {breaks} trap(s)" if breaks else ""))
        print(f"{name}: {steps} steps; {'; '.join(said)}")
    for name, who, insn in sorted({(*key, insn) for key, rows in of.differences.items() for insn in rows} - seen):
        if name in order:
            findings += 1
            print(f"FINDING {name}: the named difference with {who} at {insn!r} did not occur")
    print(f"{of.name}: {len(order)} guest(s), {findings} finding(s)")
    return 1 if findings else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
