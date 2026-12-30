# DOSSIER — `nrf52833-timer-lab-v0` (EXPERIMENTAL)

A **timer** of Nordic's nRF52833, the chip of the micro:bit V2. Opened by `MCU-NRF52833.2` (`2026-12-30`,
[`docs/tasks/MCU-NRF52833.md`](../../docs/tasks/MCU-NRF52833.md)): programs
measure time with it, and other devices start their work by it.

## The block

The chip has five timers. This is the map of `0x4001_A000` and `0x4001_B000`; the timers at `0x4000_8000`, `0x4000_9000` and `0x4000_A000` have
only the registers 0 to 3 of each array.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `start` | the timer runs |
| `0x004` | `stop` | it stands |
| `0x008` | `count` | one more, in the counter mode |
| `0x00c` | `clear` | the counter is 0 |
| `0x010` | `shutdown` | the timer is turned off |
| `0x040` to `0x054` | `capture0…5` | the counter is written to CC n |
| `0x140` to `0x154` | `compare0…5` | the counter has reached CC n |
| `0x200` | `shorts` | what an event does inside the timer |
| `0x304` | `intenset` | a 1 lets an event interrupt |
| `0x308` | `intenclr` | a 1 ends that |
| `0x504` | `mode` | a timer or a counter |
| `0x508` | `bitmode` | how many bits the counter has |
| `0x510` | `prescaler` | the power of two that divides the clock |
| `0x540` to `0x554` | `cc0…5` | a value to wait for, or one that was taken |

The expected reads in `expectations/` were derived from the product specification by hand, before a program ran. The model is `crates/semulith-board/src/nrf52833_timer.rs`, and the rules that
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
| `PRESCALER-PHASE` | the length of the first step after `START` or `CLEAR` | a whole one; `STOP` forgets the part that has passed |
| `PRESCALER-MORE` | a prescaler above 9 | divides by its power of two as well |
| `MODE-OTHER` | the values 2 and 3 of `MODE` | a counter, like 1 |
| `RUNNING-CHANGE` | a new `PRESCALER` or `BITMODE` while the timer runs | counts at once |
| `NARROWER` | a counter with more bits than the new width | loses the upper ones |
| `SHUTDOWN` | the task `SHUTDOWN` | stops the timer and clears the counter |

## State and scope

The model holds the counter, whether it runs, the part of a step that has passed, the six registers and the settings
([`state.sexp`](state.sexp)). It is told of each cycle of the 16 MHz clock.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 37 rules: 24 the product specification states, 13 that a board has to answer |
| `contract-obligations.sexp` | the same 37 as promises, each with a positive and a negative check in `crates/semulith-board/src/nrf52833_timer/checks.rs` |
| `expectations/` | 10 steps in 2 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
