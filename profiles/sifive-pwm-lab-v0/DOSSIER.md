# DOSSIER — `sifive-pwm-lab-v0` (EXPERIMENTAL)

A **pulse-width modulator** of SiFive's FE310-G002: a counter, four comparators, and four outputs that can dim a light or turn a motor.
Opened by `MCU-FE310.2` (`2026-12-28`, [`docs/tasks/MCU-FE310.md`](../../docs/tasks/MCU-FE310.md)). The chip has three, and the lights of the HiFive1 are on one of them.

> **Claim scope.** EXPERIMENTAL. This dossier is the block's contract, and its model is `crates/semulith-board/src/pwm.rs`. No board composes it
> yet. The expected reads were derived from the manual by hand, not read off the model.

## The source

One ([`sources.sexp`](sources.sexp)): chapter 20 of the FE310-G002 manual v1p7, read whole. Its Figure 10 has the circuit, and the Figures 11
and 12 have waveforms over time, from which some expected values were read.

## The register contract

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `pwmcfg` | the settings and the pending bits |
| `0x008` | `pwmcount` | the count |
| `0x010` | `pwms` | the part of the count that is compared |
| `0x020` to `0x02c` | `pwmcmp0…3` | the four compare values |

The first of the three has comparators of 8 bits, and the others have 16. The model takes the width when it is made.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `ACCESS-OTHER` | an access of another width | refused |
| `RESERVED` | an offset without a register | reads 0, ignores the write, and counts it |
| `RESERVED-BITS` | the reserved bits | read 0 and ignore writes |
| `PWMS-WRITE` | a write to `pwms` | ignored |
| `CARRY-STOPPED` | a counter that stands still at the last value | it stays there |
| `CENTER-HOLD` | the second half of a centred cycle | the comparison itself, as in the figure |
| `RESET-KEPT` | what the registers marked X hold after a reset | 0 |

## State and scope

The model holds the registers, the pending bits, and one flip-flop of the figure ([`state.sexp`](state.sexp)).

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 24 rules: 17 the manual states, 7 that a board has to answer |
| `contract-obligations.sexp` | the same 24 as promises, each with a positive and a negative check in `crates/semulith-board/src/pwm/checks.rs` |
| `expectations/` | 23 steps in 4 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
