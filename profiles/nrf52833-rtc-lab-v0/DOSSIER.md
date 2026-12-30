# DOSSIER — `nrf52833-rtc-lab-v0` (EXPERIMENTAL)

A **real-time counter** (RTC) of Nordic's nRF52833, the chip of the micro:bit V2. Opened by `MCU-NRF52833.2` (`2026-12-30`,
[`docs/tasks/MCU-NRF52833.md`](../../docs/tasks/MCU-NRF52833.md)): programs
sleep by it: it needs only the slow clock, and wakes the processor at a chosen moment.

## The block

The chip has three. This is the map of `0x4001_1000` and `0x4002_4000`; the one at `0x4000_B000` has only the registers 0 to 2 for compares.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `start` | the counter runs |
| `0x004` | `stop` | it stands |
| `0x008` | `clear` | it is 0 |
| `0x00c` | `trigovrflw` | it is 0xfffff0 |
| `0x100` | `tick` | the counter has gone on |
| `0x104` | `ovrflw` | it has come to its end |
| `0x140` to `0x14c` | `compare0…3` | it has reached CC n |
| `0x304` | `intenset` | a 1 lets an event interrupt |
| `0x308` | `intenclr` | a 1 ends that |
| `0x340` | `evten` | the events that other devices get |
| `0x344` | `evtenset` | a 1 adds an event |
| `0x348` | `evtenclr` | a 1 takes one away |
| `0x504` | `counter` | the counter |
| `0x508` | `prescaler` | steps of the clock for one of the counter, less one |
| `0x540` to `0x54c` | `cc0…3` | a value to wait for |

The expected reads in `expectations/` were derived from the product specification by hand, before a program ran. The model is `crates/semulith-board/src/nrf52833_rtc.rs`, and the rules that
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
| `STARTED-WHEN` | `PRESCALER` while a task waits for its edge | takes no value from the task `START` on until a `STOP` has had its effect |
| `TASKS-TOGETHER` | two opposite tasks that wait for the same edge | the later one counts |
| `COMPARE-START` | the first step after a start | makes its event like any other |
| `COMPARE-JUMP` | `TRIGOVRFLW` to the value of a `CC` | no event |
| `CC-LATE` | a new `CC` that is one ahead, and the old one | the new value is missed, and the old one still counts for one step |

## State and scope

The model holds the counter, the part of a period that has passed, the registers for compares, and the tasks that wait for an
edge of the slow clock ([`state.sexp`](state.sexp)). It is told of both edges of that clock.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 38 rules: 26 the product specification states, 12 that a board has to answer |
| `contract-obligations.sexp` | the same 38 as promises, each with a positive and a negative check in `crates/semulith-board/src/nrf52833_rtc/checks.rs` |
| `expectations/` | 10 steps in 2 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
