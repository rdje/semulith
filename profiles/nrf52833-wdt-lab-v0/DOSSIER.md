# DOSSIER — `nrf52833-wdt-lab-v0` (EXPERIMENTAL)

The **watchdog** (WDT) of Nordic's nRF52833, the chip of the micro:bit V2. Opened by `MCU-NRF52833.2` (`2026-12-30`,
[`docs/tasks/MCU-NRF52833.md`](../../docs/tasks/MCU-NRF52833.md)): a program that
hangs has to come to an end by itself.

## The block

The watchdog has 4 KiB of addresses, from `0x4001_0000` on.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `start` | the watchdog runs |
| `0x100` | `timeout` | the counter has come to its end |
| `0x304` | `intenset` | a 1 lets the event interrupt |
| `0x308` | `intenclr` | a 1 ends that |
| `0x400` | `runstatus` | whether it runs |
| `0x404` | `reqstatus` | the requests that are missing |
| `0x504` | `crv` | where the counter begins, 32 bits |
| `0x508` | `rren` | the registers for requests that are needed |
| `0x50c` | `config` | whether it goes on during sleep and halt |
| `0x600` to `0x61c` | `rr0…7` | a request |

The expected reads in `expectations/` were derived from the product specification by hand, before a program ran. The model is `crates/semulith-board/src/nrf52833_wdt.rs`, and the rules that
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
| `START-AGAIN` | a second `START` | nothing |
| `REQUEST-EARLY` | a request before the start | is forgotten |
| `REQUEST-NONE` | `RREN` 0 | the counter is never reloaded |
| `REQUEST-READ` | a read of `RR` | 0 |
| `CRV-SMALL` | `CRV` below 15 | is taken like any other value |
| `INTERRUPT-WHEN` | an interrupt that is disabled after the event | the reset still comes two steps after the event |
| `PAUSE-END` | a pause between the event and the reset | does not delay the reset |

## State and scope

The model holds the counter, the requests that are missing, and the settings ([`state.sexp`](state.sexp)). It is told of each step of
the slow clock and what the processor does in it, and says when the chip is reset.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 39 rules: 25 the product specification states, 14 that a board has to answer |
| `contract-obligations.sexp` | the same 39 as promises, each with a positive and a negative check in `crates/semulith-board/src/nrf52833_wdt/checks.rs` |
| `expectations/` | 8 steps in 2 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
