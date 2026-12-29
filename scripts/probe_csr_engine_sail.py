#!/usr/bin/env python3
"""CSR-ENGINE-SAIL: the lab engine and the pinned Sail answer each CSR access alike, under the matched configuration.

P4-SYSTEM.23 slice b3 (decision_the-csr-set-meets-its-pinned-minimum.md). Every CSR of the state table and of the author
probe's reserved list is accessed from M, from S and from U, one guest per CSR and mode: a read of its reset value, then
four writes (zero, all ones and the two alternating patterns), each read back. Every access runs under a handler that
records mcause and mtval in x30/x29 and returns past it (`mret`, to the mode the trap came from). Each producer's trace
is read as one outcome per access: a trap with its cause and value, a write that completed, or the value a read
returned.

An access may differ only where RESIDUALS names it, each with the latitude the architecture or the matched configuration
gives; a named access that agrees is stale and fails too, so the list cannot outlive what it records.

Usage, from the repository root:
    python3 -B scripts/probe_csr_engine_sail.py                     # exit 0 when every access agrees or is named
    python3 -B scripts/probe_csr_engine_sail.py --engine PATH       # another engine binary, e.g. b1's parent (RED)
    python3 -B scripts/probe_csr_engine_sail.py --mutation NAME     # a control; exit 1, its accesses named
Mutations: `sail-vendorid` (the reference's vendorid reads 1), `sail-medeleg` (its medeleg bit 0 not delegatable),
`residual-dropped` (mcountinhibit's residual removed), `residual-stale` (a residual named for mhartid, which agrees).
Where the pinned Sail binary is absent or differs from its pin (a fresh clone, hosted CI: `make refs` acquires only the
encoding tables), nothing runs and the summary says every guest skipped; a skip is never a pass. The engine is built and
copied under the author probe's lock (`probe_csr_author_engine.private_engine`). Nothing is written outside target/."""
from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
from hang_guard import HANG  # noqa: E402
import dossier_sexp as D  # noqa: E402
import probe_csr_author_engine as AE  # noqa: E402
import run_rv64gc_sail as Sail  # noqa: E402
from riscv_asm import Assembler, write_elf64  # noqa: E402

UNIT = ROOT / "profiles/rv64gc-lab-v0"
ENTRY = 0x80000000
SENTINEL = 0x5A5
MODES = ("M", "S", "U")
PATTERNS = (("0", 0), ("ones", (1 << 64) - 1), ("5s", 0x5555555555555555), ("As", 0xAAAAAAAAAAAAAAAA))
LABELS = ("reset read",) + tuple(f"{kind} {name}" for name, _ in PATTERNS for kind in ("write", "read-back"))
HANDLER = ["csrrs x30, mcause, x0", "csrrs x29, mtval, x0", "csrrs x28, mepc, x0", "addi x28, x28, 4",
           "csrrw x0, mepc, x28", "mret"]

# Each access the two producers may answer differently, with the latitude that allows it: (CSR, modes, labels, reason).
# Only M-mode and S-mode accesses appear: from U every one of these traps on both, as every refused access does.
AFTER = tuple(f"read-back {name}" for name, _ in PATTERNS[1:])
READS = tuple(label for label in LABELS if "write" not in label)
ZICNTR = ("the matched configuration disables Zicntr, which has no time source there, so Sail refuses the counter "
          "(the reference row's named cycle read); the counters case's own overlay holds them")
RESIDUALS = (
    ("mstatus", "M", ("read-back 5s",),
     "MPP is WARL and 2 is reserved: the engine keeps the old value (the state table's one-of 0, 1, 3) and Sail "
     "legalizes it to U (RVP-MACHINE §2.1.1.6.1)"),
    ("mie", "M", ("read-back ones", "read-back As"),
     "a bit of mie must be writable if its interrupt can ever become pending and otherwise may be read-only zero: the "
     "matched configuration has no machine software, timer or external interrupt source and holds MSIE, MTIE and MEIE "
     "read-only zero, and the state table keeps them writable (RVP-MACHINE §2.1.1.9)"),
    ("mcause", "M", AFTER,
     "the Exception Code is WLRL, guaranteed to hold only supported codes, and the patterns write unsupported ones "
     "(RVP-MACHINE §2.1.1.15)"),
    ("scause", "MS", AFTER,
     "the Exception Code is WLRL, guaranteed to hold only supported codes (RVP-SUPERVISOR §11.1.1.8)"),
    ("mcounteren", "M", AFTER,
     "all fields are WARL and may be read-only zero: the state table holds HPM3 to HPM31 read-only zero, no hardware "
     "performance monitor being implemented, and Sail's default writable_hpm_counters keeps them writable "
     "(RVP-MACHINE §2.1.1.11)"),
    ("scounteren", "MS", AFTER,
     "as mcounteren: HPM3 to HPM31 read-only zero here and writable on Sail (RVP-SUPERVISOR §11.1.1.6)"),
    ("mcycle", "M", LABELS, ZICNTR),
    ("minstret", "M", LABELS, ZICNTR),
    ("cycle", "M", READS, ZICNTR),
    ("time", "M", READS, ZICNTR),
    ("instret", "M", READS, ZICNTR),
    ("mcountinhibit", "M", AFTER,
     "a WARL register, whose every bit reads zero here, no counter being inhibitable, and Sail keeps CY, IR and the "
     "bits of its writable HPM counters writable (RVP-MACHINE §2.1.1.12)"),
    ("tselect", "M", LABELS,
     "the debug trigger module is optional and outside the laboratory's set, which traps it, and Sail implements "
     "tselect (the reference row's residual)"),
)


def csrs() -> dict[str, int]:
    state = D.load_state(UNIT / "state.sexp")
    table = {c["id"]: int(c["address"]) for c in state["csr"]}
    return table | AE.RESERVED_CSRS


def guest(operand: str, mode: str) -> tuple[list[str], dict[int, str]]:
    """The guest's lines and the line index of each access, by label."""
    head = ["addi x30, x0, -1", "addi x29, x0, -1", "auipc x1, 0", "addi x1, x1, HANDLER", "csrrw x0, mtvec, x1",
            "lui x2, 6", "csrrs x0, mstatus, x2"]          # FS = Dirty: the FP CSRs are reachable in every mode
    if mode != "M":                                       # MPP = S or U, mepc = the body, mret
        head += ["lui x2, 2", "addi x2, x2, -2048", "csrrc x0, mstatus, x2"]
        if mode == "S":
            head += ["lui x2, 1", "addi x2, x2, -2048", "csrrs x0, mstatus, x2"]
        head += ["auipc x2, 0", "addi x2, x2, 16", "csrrw x0, mepc, x2", "mret"]
    lines, at = list(head), {}
    lines += [f"addi x3, x0, {SENTINEL}", f"csrrs x3, {operand}, x0"]
    at[len(lines) - 1] = "reset read"
    for name, value in PATTERNS:
        lines += AE.LOADS[value] + [f"csrrw x0, {operand}, x2"]
        at[len(lines) - 1] = f"write {name}"
        lines += [f"addi x3, x0, {SENTINEL}", f"csrrs x3, {operand}, x0"]
        at[len(lines) - 1] = f"read-back {name}"
    lines += ["addi x5, x0, 1", "jal x0, 0"]              # a self-loop: the budget's excess runs here
    offset = (len(lines) - 2) * 4                         # from the auipc (line 2) to the handler
    return [line.replace("HANDLER", str(offset)) for line in lines] + HANDLER, at


Seq = list[tuple[int, dict[int, int]]]                    # per step: pc, the GPRs it wrote


def outcomes(seq: Seq, at: dict[int, str], handler: int) -> dict[str, tuple]:
    """One outcome per access: ('trap', mcause, mtval), ('done',) for a write, ('read', value), or ('unreached',)."""
    pcs = {ENTRY + 4 * i: label for i, label in at.items()}
    regs: list[dict[int, int]] = []
    state: dict[int, int] = {}
    for _, writes in seq:
        state = state | writes
        regs.append(state)
    out = {label: ("unreached",) for label in at.values()}
    for i, (pc, _) in enumerate(seq):
        label = pcs.get(pc)
        if label is None or out[label] != ("unreached",):
            continue
        if i + 1 < len(seq) and seq[i + 1][0] == handler:
            after = regs[min(i + 2, len(regs) - 1)]
            out[label] = ("trap", after.get(30), after.get(29))
        elif label.startswith("write"):
            out[label] = ("done",)
        else:
            out[label] = ("read", regs[i].get(3))
    return out


def run_engine(engine: Path, elf: Path, steps: int) -> Seq:
    p = subprocess.run([str(engine), "run", str(elf), "--profile=rv64gc-lab-v0", f"--steps={steps}"],
                       capture_output=True, text=True, timeout=HANG, check=False)
    seq: Seq = []
    for line in p.stdout.splitlines():
        if m := re.match(r"\[(\d+)\] \[\w\]: (0x[0-9a-f]+)$", line):
            seq.append((int(m[2], 16), {}))
        elif (m := re.match(r"x(\d+) <- (0x[0-9a-f]+)$", line)) and seq:
            seq[-1][1][int(m[1])] = int(m[2], 16)
    if len(seq) != steps:
        raise SystemExit(f"CSR-ENGINE-SAIL: REFUSED — the engine ran {len(seq)} of {steps} steps on {elf.name} "
                         f"(rc={p.returncode})")
    return seq


def run_sail(binary: Path, config: Path, elf: Path, steps: int) -> Seq:
    trace = elf.with_suffix(".trace")
    p = subprocess.run([str(binary), "--config-override", str(config), "--inst-limit", str(steps), "--trace-instr",
                        "--trace-gpr", "--trace-output", str(trace), str(elf)],
                       capture_output=True, text=True, timeout=HANG, check=False)
    if p.returncode != 0 or not trace.is_file():
        raise SystemExit(f"CSR-ENGINE-SAIL: REFUSED — Sail failed on {elf.name} (rc={p.returncode})")
    rows, _ = Sail.parse_trace(trace.read_text())
    seq = [(rows[k].pc, {int(r[1:]): v for r, v in rows[k].writes.items()}) for k in sorted(rows)]
    if len(seq) != steps:
        raise SystemExit(f"CSR-ENGINE-SAIL: REFUSED — Sail ran {len(seq)} of {steps} steps on {elf.name}")
    return seq


def sail_config(scratch: Path, mutation: str | None) -> Path:
    """The profile override, materialized as `materialize_sail_override` does but into this run's scratch: the gate runs
    the arms at once, and a shared file rewritten by one arm could be read half-written by another's Sail. A control
    changes it through Sail's published configuration keys."""
    doc = D.load(UNIT / "reference/sail-rv64gc-lab-v0.override.sexp")
    if mutation == "sail-vendorid":
        doc.setdefault("platform", {})["vendorid"] = 1
    elif mutation == "sail-medeleg":   # medeleg's bit 0 (instruction address misaligned) no longer delegatable
        doc["base"]["medeleg"]["delegatable_bits"]["value"] = "0x0000_0000_0000_B3FE"
    private = scratch / "override.json"
    private.write_text(json.dumps(doc, indent=2) + "\n")
    return private


def show(o: tuple) -> str:
    if o[0] == "trap":
        return f"trap cause {o[1]} tval {o[2]:#x}" if isinstance(o[2], int) else f"trap cause {o[1]}"
    return f"reads {o[1]:#x}" if o[0] == "read" and isinstance(o[1], int) else o[0]


def residual_rows(mutation: str | None) -> list[tuple]:
    rows = list(RESIDUALS)
    if mutation == "residual-dropped":
        rows = [r for r in rows if r[0] != "mcountinhibit"]
    if mutation == "residual-stale":
        rows.append(("mhartid", "M", ("reset read",), "a control: mhartid agrees"))
    return rows


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--engine", type=Path)
    ap.add_argument("--residuals", action="store_true", help="also print each named access's two answers")
    ap.add_argument("--mutation", choices=("sail-vendorid", "sail-medeleg", "residual-dropped", "residual-stale"))
    args = ap.parse_args(argv)
    table = csrs()
    guests = len(table) * len(MODES)
    where = f"{guests} guests over {len(table)} CSRs from M, S and U"
    try:
        binary = Sail.reference_binary()
    except Sail.SailError as exc:
        print(f"CSR-ENGINE-SAIL: {where}; {guests} skipped (absent here): {exc}")
        return 0
    asm = Assembler(UNIT / "encoding.sexp")
    rows = residual_rows(args.mutation)
    named = {(csr, mode, label): reason for csr, modes, labels, reason in rows for mode in modes for label in labels}
    (ROOT / "target/tmp").mkdir(parents=True, exist_ok=True)
    differ, covered, accesses = [], set(), 0
    with tempfile.TemporaryDirectory(dir=ROOT / "target/tmp", prefix="csr-engine-sail.") as tmp:
        scratch = Path(tmp)
        if args.engine is not None:
            engine = args.engine.resolve()
        else:
            try:
                engine = AE.private_engine(scratch)
            except AE.EngineUnbuilt as exc:
                print(f"CSR-ENGINE-SAIL: REFUSED — the engine did not build {exc}", file=sys.stderr)
                return 2
        config = sail_config(scratch, args.mutation)
        for csr, address in table.items():
            operand = str(address) if csr in AE.RESERVED_CSRS else csr    # the assembler knows only the state table
            for mode in MODES:
                lines, at = guest(operand, mode)
                handler = ENTRY + 4 * (len(lines) - len(HANDLER))
                steps = len(lines) + len(HANDLER) * len(at) + 4
                elf = scratch / f"{csr}-{mode}.elf"
                write_elf64(elf, ENTRY, asm.assemble_image(lines, base=ENTRY), asm.ialign)
                e = outcomes(run_engine(engine, elf, steps), at, handler)
                s = outcomes(run_sail(binary, config, elf, steps), at, handler)
                for label in LABELS:
                    accesses += 1
                    key = (csr, mode, label)
                    if e[label] == ("unreached",) or s[label] == ("unreached",):
                        differ.append(f"  {csr} {mode} {label}: unreached "
                                      f"(engine {show(e[label])}, Sail {show(s[label])})")
                    elif e[label] == s[label]:
                        if key in named:
                            differ.append(f"  {csr} {mode} {label}: named residual, but both {show(e[label])} (stale)")
                    elif key in named:
                        covered.add(key)
                        if args.residuals:
                            print(f"  named: {csr} {mode} {label}: engine {show(e[label])}, Sail {show(s[label])}")
                    else:
                        differ.append(f"  {csr} {mode} {label}: engine {show(e[label])}, Sail {show(s[label])}")
    for line in differ:
        print(line)
    print(f"CSR-ENGINE-SAIL: {where}, {accesses} accesses: {len(differ)} differ, {len(covered)} named residual "
          f"({len(rows)} residuals)")
    return 1 if differ else 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
