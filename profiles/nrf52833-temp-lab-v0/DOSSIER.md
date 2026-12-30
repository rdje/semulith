# DOSSIER — `nrf52833-temp-lab-v0` (EXPERIMENTAL)

The **temperature sensor** (TEMP) of Nordic's nRF52833, the chip of the micro:bit V2. Opened by `MCU-NRF52833.2` (`2026-12-30`,
[`docs/tasks/MCU-NRF52833.md`](../../docs/tasks/MCU-NRF52833.md)): the board shows its
temperature with it.

## The block

The sensor has 4 KiB of addresses, from `0x4000_C000` on.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `start` | a measurement begins |
| `0x004` | `stop` | it ends without a result |
| `0x100` | `datardy` | a result is there |
| `0x304` | `intenset` | a 1 lets the event interrupt |
| `0x308` | `intenclr` | a 1 ends that |
| `0x508` | `temp` | the result, in quarters of a degree |
| `0x520` to `0x534` | `a0…5` | the slope of a part, 12 bits |
| `0x540` to `0x554` | `b0…5` | the offset of a part, 14 bits |
| `0x560` to `0x570` | `t0…4` | the end of a part, 8 bits |

The expected reads in `expectations/` were derived from the product specification by hand, before a program ran. The model is `crates/semulith-board/src/nrf52833_temp.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/nrf52_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `TASK-OTHER` | a write of another value than 1 to a task | starts nothing |
| `TASK-READ` | a read of a task | 0 |
| `EVENT-OTHER` | a write of another value than 0 to an event | is ignored |
| `INTERRUPT-END` | the end of a request | with the store that clears its event or disables it |
| `ACCESS-OTHER` | a misaligned access, or not one of 32 bits | refused |
| `RESERVED` | an offset that the overview does not name | reads 0, ignores the write, and counts it |
| `RESERVED-BITS` | the reserved bits | read 0 and ignore writes |
| `CURVE` | the slopes, offsets and borders | are kept, and change no result |
| `TIME` | the time for a measurement | always the typical one, 36 µs |
| `EXACT` | the error of a result | there is none |
| `RANGE` | a temperature outside of -40 °C to 105 °C | is measured like any other |
| `MOMENT` | the moment a result belongs to | the end of the measurement |
| `START-AGAIN` | a second `START` | nothing |
| `RESULT-KEPT` | `TEMP` after a `STOP` | keeps the last result |

## State and scope

The model holds the last result, the time until the next one, and the registers of the correction ([`state.sexp`](state.sexp)). The
board tells it how warm the chip is, and of each microsecond.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 29 rules: 15 the product specification states, 14 that a board has to answer |
| `contract-obligations.sexp` | the same 29 as promises, each with a positive and a negative check in `crates/semulith-board/src/nrf52833_temp/checks.rs` |
| `expectations/` | 5 steps in 1 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
