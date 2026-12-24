# Introduction

`netboard-lab-v0` is the project's first **board**: a minimal virtual platform composing
`rv64gc-lab-v0` version 2 — accepted since `2026-12-23`, and the board itself since
`2026-12-24` — with exactly two devices, the SiFive UART (serial console) and the LAN9118 wired
NIC, and nothing else. Memory, reset and the serial console are present; timer devices and
interrupt controllers are **absent by contract**, and that is the design's sharpest edge: the
guest has its own hart's clock and timer interrupt, but the CPU contract admits no interrupt
source outside the hart, so a CLINT or PLIC would break the contract, not add a feature. Until
`P5-BOARD.13` (`2026-12-23`) the board composed `rv64i-lab-v0`.

The canonical definition is `profiles/netboard-lab-v0/board.sexp`, gated by
`schema/board.sexp` — the first non-processor source-of-truth schema — and it **pins
versions, not names**: the processor by unit id + version + the GATE-REPORT-gated
dossier content digest; each device by its datasheet's material id + revision + sha256.

The board's network device is its window on the world from v0: the LAN9118 is
programmed-I/O, so every device effect reaches the guest through its own MMIO accesses;
receive is recorded-trace replay (deterministic, evidence-grade, re-runnable in a fresh
clone), transmit is a recording sink, and a live host socket stays laboratory play at
the `Environment` boundary, never inside an evidence claim.

> **Status: accepted**, on finite evidence and within declared limits (`decision_release-netboard-lab-v0.md`).
> The board's own gate, `BOARD`, reads `passed`. The composition can never
> outrank its processor.
