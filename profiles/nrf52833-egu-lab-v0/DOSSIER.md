# DOSSIER — `nrf52833-egu-lab-v0` (EXPERIMENTAL)

An **event generator** of Nordic's nRF52833, the chip of the micro:bit V2. Opened by `MCU-NRF52833.2` (`2026-12-30`,
[`docs/tasks/MCU-NRF52833.md`](../../docs/tasks/MCU-NRF52833.md)): the smallest device of
the chip. It has nothing but what all of them have: tasks, events and an interrupt. So it is the first one.

## The block

A generator has 4 KiB of addresses; the chip has six, from `0x4001_4000` to `0x4001_9000`.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` to `0x03c` | `trigger0…15` | a write of 1 makes event n |
| `0x100` to `0x13c` | `triggered0…15` | event n has happened |
| `0x300` | `inten` | the events that interrupt |
| `0x304` | `intenset` | a 1 lets an event interrupt |
| `0x308` | `intenclr` | a 1 ends that |

The expected reads in `expectations/` were derived from the product specification by hand, before a program ran. The model is `crates/semulith-board/src/nrf52833_egu.rs`, and the rules that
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

## State and scope

The model holds the events and which of them interrupt ([`state.sexp`](state.sexp)). It says whether the device requests its interrupt, and which
events have happened for the interconnect.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 17 rules: 10 the product specification states, 7 that a board has to answer |
| `contract-obligations.sexp` | the same 17 as promises, each with a positive and a negative check in `crates/semulith-board/src/nrf52833_egu/checks.rs` |
| `expectations/` | 6 steps in 1 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
