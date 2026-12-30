# DOSSIER — `nrf52833-rng-lab-v0` (EXPERIMENTAL)

The **random number generator** (RNG) of Nordic's nRF52833, the chip of the micro:bit V2. Opened by `MCU-NRF52833.2` (`2026-12-30`,
[`docs/tasks/MCU-NRF52833.md`](../../docs/tasks/MCU-NRF52833.md)): games on the board
need it, and so does its radio.

## The block

The generator has 4 KiB of addresses, from `0x4000_D000` on.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `start` | the generator runs |
| `0x004` | `stop` | it stands |
| `0x100` | `valrdy` | a new number is ready |
| `0x200` | `shorts` | one number, and then a stop |
| `0x304` | `intenset` | a 1 lets the event interrupt |
| `0x308` | `intenclr` | a 1 ends that |
| `0x504` | `config` | whether a bias is corrected |
| `0x508` | `value` | the number, 8 bits |

The expected reads in `expectations/` were derived from the product specification by hand, before a program ran. The model is `crates/semulith-board/src/nrf52833_rng.rs`, and the rules that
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
| `NUMBERS` | which numbers come | a sequence (SplitMix64, its highest eight bits) from a seed that the board gives; a reset does not begin it again |
| `BIAS` | the bias without the correction | there is none |
| `TIME` | the time for a number | always the typical one: 30 µs, or 120 µs with the correction |
| `START-AGAIN` | a second `START` | nothing |
| `STOP-HALF` | the number in the making at a `STOP` | is lost, and `VALUE` keeps the last one |
| `CONFIG-WHEN` | a new setting while the generator runs | counts from the next number on |

## State and scope

The model holds the last number, the time until the next one, and the place in its sequence ([`state.sexp`](state.sexp)). It is told
of each microsecond.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 29 rules: 16 the product specification states, 13 that a board has to answer |
| `contract-obligations.sexp` | the same 29 as promises, each with a positive and a negative check in `crates/semulith-board/src/nrf52833_rng/checks.rs` |
| `expectations/` | 9 steps in 2 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
