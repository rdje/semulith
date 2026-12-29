#!/usr/bin/env python3
"""CSR-AUTHOR-ENGINE: the expectations author and the lab engine keep the same bits of every CSR the author writes.

P4-SYSTEM.20 slice b1 (decision_csr-write-three-producers.md, "a probe holding the author to the engine, each CSR field by
field"). For each CSR the author can write, a short guest writes a sequence of values and reads the CSR back into x3; the
author derives the read-back spec-side (`derive_snapshot`) and the engine runs the same image (`semulith run`). A case
agrees when both read back the same value. The values are chosen to reach every field: all ones, zero, the two alternating
patterns, and for a CSR with a `one-of` field each legal value followed by each illegal one, so a field that must keep its
old value is seen keeping it.

A second family (P4-SYSTEM.20 slice b2) is what the profile leaves out: a CSR the state table does not declare, read with
`csrrs`, and a SYSTEM word the encoding does not decode, each under a handler that records mcause and mtval. Both
producers must deliver the same trap (decision_the-author-derives-what-the-profile-leaves-out.md).

Usage, from the repository root:
    python3 -B scripts/probe_csr_author_engine.py              # every case; exit 0 when all agree
    python3 -B scripts/probe_csr_author_engine.py --mutation tvec-mode-bit0
                                                               # the author's pre-b1 tvec rule; exit 1, its cases named
    python3 -B scripts/probe_csr_author_engine.py --mutation reserved-refuses
                                                               # the author's pre-b2 refusal; exit 1, every trap case named
The engine is built (`cargo build -q --offline -p semulith-cli`) and copied into this run's scratch under a lock every
invocation shares, and the cases run the copy (XTASK.22). Nothing is written outside target/."""
from __future__ import annotations

import argparse
import fcntl
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
from hang_guard import HANG  # noqa: E402
import derive_rv64gc_expectations as Author  # noqa: E402
from riscv_asm import Assembler, write_elf64  # noqa: E402

UNIT = ROOT / "profiles/rv64gc-lab-v0"
ENGINE = ROOT / "target/debug/semulith"
LOCK = ROOT / "target/tmp/csr-author-engine.lock"
CSRS = ("medeleg mideleg mtvec stvec mepc sepc mcause scause mtval stval mscratch sscratch mie sie mip sip "
        "mcounteren scounteren menvcfg senvcfg stimecmp fflags frm fcsr "
        "mvendorid marchid mimpid mconfigptr mcountinhibit").split()  # P4-SYSTEM.23: senvcfg and the four read-only-zero registers
FP = {"fflags", "frm", "fcsr"}
SENTINEL = 0x5A5

# How a 64-bit value reaches x2 with real instructions only (x4 is scratch; x3 is the read-back).
LOADS = {
    0: ["addi x2, x0, 0"],
    (1 << 64) - 1: ["addi x2, x0, -1"],
    0x5555555555555555: ["lui x2, 0x55555", "addi x2, x2, 0x555", "slli x4, x2, 32", "or x2, x2, x4"],
    0xAAAAAAAAAAAAAAAA: ["lui x2, 0x55555", "addi x2, x2, 0x555", "slli x4, x2, 32", "or x2, x2, x4",
                         "xori x2, x2, -1"],
}
for small in range(1, 4):
    LOADS[small] = [f"addi x2, x0, {small}"]


def one_of_fields(name: str) -> list[tuple[int, list[int], int]]:
    """(bit_lo, legal values, field width) for every `one-of` field the state table declares for `name`."""
    import dossier_sexp as D
    doc = D.load_state(UNIT / "state.sexp")
    csr = next((c for c in doc.get("csr", []) if c["id"] == name), None)
    out = []
    for f in (csr or {}).get("fields", []):
        lg = f.get("legalize") or {}
        if lg.get("kind") == "one-of":
            out.append((f["bit_lo"], lg["values"], f["bit_hi"] - f["bit_lo"] + 1))
    return out


def cases() -> list[tuple[str, tuple[int, ...]]]:
    out = []
    for c in CSRS:
        for v in (0, (1 << 64) - 1, 0x5555555555555555, 0xAAAAAAAAAAAAAAAA):
            out.append((c, (v,)))
        for lo, legal, width in one_of_fields(c):
            illegal = [x for x in range(1 << width) if x not in legal]
            for good in legal:
                for bad in illegal:
                    first, second = good << lo, bad << lo
                    if first in LOADS and second in LOADS:
                        out.append((c, (first, second)))
    return out


# The reserved family: CSRs outside the state table (the measured twelve less senvcfg and mconfigptr, which joined the
# state table at P4-SYSTEM.23 b1, and mcountinhibit, which joined it at P4-SYSTEM.26 c)
# and SYSTEM words outside the encoding.
RESERVED_CSRS = {"hstatus": 0x600, "hedeleg": 0x602, "hgatp": 0x680, "vsstatus": 0x200, "pmpcfg0": 0x3A0,
                 "pmpaddr0": 0x3B0, "tselect": 0x7A0, "mseccfg": 0x747,
                 "unnamed-0x7c0": 0x7C0}
NAMED_WORDS = {"hfence.vvma": 0x22000073, "hfence.gvma": 0x62000073, "hlv.b": 0x60004073, "sinval.vma": 0x16000073,
               "sfence.w.inval": 0x18000073, "dret": 0x7B200073, "wrs.nto": 0x00D00073, "mnret": 0x70200073}
# Bound at import, before any mutation: which words are reserved is the encoding's answer, never the mutated author's.
ENCODING_DECODES = Author.decodes_with
HANDLER = ["auipc x1, 0", "addi x1, x1, 16", "csrrw x0, mtvec, x1", "jal x0, 16",
           "csrrs x30, mcause, x0", "csrrs x29, mtval, x0", "jalr x0, x27, 0",
           "auipc x27, 0", "addi x27, x27, 12"]


def reserved_cases(asm: Assembler) -> list[tuple[str, int]]:
    """(label, word): each CSR above read into x3, each named word, and every `funct7 << 25 | 0x73` the encoding does not
    decode (rs2, rs1 and rd zero), so a new SYSTEM row in the encoding leaves this family by itself."""
    decodes = ENCODING_DECODES(asm)
    out = [(f"csrrs {name}", (addr << 20) | (2 << 12) | (3 << 7) | 0x73) for name, addr in RESERVED_CSRS.items()]
    out += [(name, word) for name, word in NAMED_WORDS.items()]
    out += [(f"funct7 {f7:#04x}", (f7 << 25) | 0x73) for f7 in range(128) if not decodes((f7 << 25) | 0x73)]
    for label, word in out:
        if decodes(word) and not label.startswith("csrrs"):
            raise SystemExit(f"probe_csr_author_engine: {label} {word:#010x} decodes in the encoding; it is not reserved")
    return out


def reserved_text(word: int) -> str:
    return "\n".join(HANDLER + [f".word {word:#x}", "addi x5, x0, 1"]) + "\n"


def author_trap(text: str):
    try:
        # 11 boundaries: nine of setup and handler, the access, the return past it
        snap = Author.derive_snapshot(text.encode(), program="probe.s", instructions=11)
    except Exception as exc:  # noqa: BLE001 — a refusal is a result
        return f"REFUSED {type(exc).__name__}"
    writes = {}
    for st in snap.steps:
        writes.update(dict(st.writes))
    return (writes.get(30, "none"), writes.get(29, "none"))


def engine_trap(text: str, asm: Assembler, scratch: Path, engine: Path):
    elf = scratch / "reserved.elf"
    write_elf64(elf, Author.ENTRY, asm.assemble_image(text.splitlines(), base=Author.ENTRY), asm.ialign)
    p = subprocess.run([str(engine), "run", str(elf), "--profile=rv64gc-lab-v0", "--steps=11"],
                       capture_output=True, text=True, timeout=HANG, check=False)
    last = lambda r: (lambda f: int(f[-1], 16) if f else "none")(re.findall(rf"x{r} <- (0x[0-9a-f]+)", p.stdout))  # noqa: E731
    return (last(30), last(29))


def guest(csr: str, values: tuple[int, ...]) -> str:
    lines = ["lui x2, 6", "csrrs x0, mstatus, x2"] if csr in FP else []   # FS = Dirty, so the FP CSRs are reachable
    for v in values:
        lines += LOADS[v] + [f"csrrw x0, {csr}, x2"]
    # x3 is seeded first: the engine prints a register only when it changes, so a read-back equal to x3's old value would
    # print nothing. 0x5a5 mixes odd and even bits, so no written pattern, under any mask, reads back as it.
    return "\n".join(lines + [f"addi x3, x0, {SENTINEL}", f"csrrs x3, {csr}, x0"]) + "\n"


def author_reads(text: str) -> int | str:
    n = len(text.splitlines())
    try:
        snap = Author.derive_snapshot(text.encode(), program="probe.s", instructions=n)
    except Exception as exc:  # noqa: BLE001 — a refusal is a result, reported as such
        return f"REFUSED {exc}"[:60]
    return dict(snap.steps[n - 1].writes).get(3, "no x3 write")


def engine_reads(text: str, asm: Assembler, scratch: Path, engine: Path) -> int | str:
    n = len(text.splitlines())
    elf = scratch / "probe.elf"
    write_elf64(elf, Author.ENTRY, asm.assemble_image(text.splitlines(), base=Author.ENTRY), asm.ialign)
    p = subprocess.run([str(engine), "run", str(elf), "--profile=rv64gc-lab-v0", f"--steps={n}"],
                       capture_output=True, text=True, timeout=HANG, check=False)
    found = re.findall(r"x3 <- (0x[0-9a-f]+)", p.stdout)
    if not found or int(found[-1], 16) == SENTINEL:
        return f"no x3 write (rc={p.returncode})" if p.returncode else "no x3 write"
    return int(found[-1], 16)


class EngineUnbuilt(Exception):
    """The engine did not build; the message says how."""


def private_engine(scratch: Path) -> Path:
    """Build the engine and copy it into `scratch`, holding the lock every invocation of this probe takes (XTASK.22).

    A build with nothing to compile still replaces target/debug/semulith, and the gate's prefetch pool runs this probe's
    invocations at once, so without the lock one could check, copy or run the engine while a sibling's build has it
    removed. The cases then run the private copy, which no build touches. A failed build raises `EngineUnbuilt`, its
    message saying how it failed (XTASK.21): the signal that killed it, its exit status, or the binary it did not leave."""
    LOCK.parent.mkdir(parents=True, exist_ok=True)
    with LOCK.open("w") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        built = subprocess.run(["cargo", "build", "-q", "--offline", "-p", "semulith-cli"], cwd=ROOT,
                               capture_output=True, text=True, check=False)
        if built.returncode or not ENGINE.is_file():
            status = (f"killed by signal {-built.returncode}" if built.returncode < 0 else
                      f"exit {built.returncode}" if built.returncode else f"exit 0 but {ENGINE.relative_to(ROOT)} is absent")
            raise EngineUnbuilt(f"({status}): {built.stderr.strip()[-300:]}")
        engine = scratch / "semulith"
        shutil.copy2(ENGINE, engine)
    return engine


def mutate(name: str) -> None:
    """Restore a defect the probe exists to catch, in this process's author only."""
    if name == "reserved-refuses":
        Author.declared_csrs = lambda state: range(4096)    # every address declared: an undeclared CSR refuses again
        Author.decodes_with = lambda asm: None              # no decode predicate: an undecoded SYSTEM word refuses again
        return
    if name != "tvec-mode-bit0":
        raise SystemExit(f"probe_csr_author_engine: unknown mutation {name}")
    write = Author.csr_write_value

    def legacy(h, csr, v):
        if csr in ("mtvec", "stvec"):
            h.csr[csr] = (v & ~0b11) | (v & 0b1)   # the author's rule before slice b1: MODE takes bit 0 of any value
            return
        write(h, csr, v)
    Author.csr_write_value = legacy


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--mutation")
    args = ap.parse_args(argv)
    if args.mutation:
        mutate(args.mutation)
    asm = Assembler(UNIT / "encoding.sexp")
    (ROOT / "target/tmp").mkdir(parents=True, exist_ok=True)
    differ = []
    all_cases = cases()
    with tempfile.TemporaryDirectory(dir=ROOT / "target/tmp", prefix="csr-author-engine.") as tmp:
        try:
            engine = private_engine(Path(tmp))
        except EngineUnbuilt as exc:
            print(f"CSR-AUTHOR-ENGINE: REFUSED — the engine did not build {exc}", file=sys.stderr)
            return 2
        for csr, values in all_cases:
            text = guest(csr, values)
            a, e = author_reads(text), engine_reads(text, asm, Path(tmp), engine)
            if a != e:
                fa = hex(a) if isinstance(a, int) else a
                fe = hex(e) if isinstance(e, int) else e
                differ.append(f"  {csr} <- {' then '.join(hex(v) for v in values)}: author {fa}, engine {fe}")
        reserved = reserved_cases(asm)
        for label, word in reserved:
            text = reserved_text(word)
            a, e = author_trap(text), engine_trap(text, asm, Path(tmp), engine)
            if a != e or e[0] != 2:
                show = lambda r: tuple(hex(v) if isinstance(v, int) else v for v in r) if isinstance(r, tuple) else r  # noqa: E731
                differ.append(f"  {label} ({word:#010x}): author {show(a)}, engine {show(e)}")
    for line in differ:
        print(line)
    print(f"CSR-AUTHOR-ENGINE: {len(all_cases)} write cases over {len(CSRS)} CSRs and {len(reserved)} reserved accesses, "
          f"{len(differ)} differ")
    return 1 if differ else 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
