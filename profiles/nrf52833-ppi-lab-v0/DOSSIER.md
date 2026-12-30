# DOSSIER — `nrf52833-ppi-lab-v0` (EXPERIMENTAL)

The **programmable interconnect** (PPI) of Nordic's nRF52833, the chip of the micro:bit V2. Opened by `MCU-NRF52833.2` (`2026-12-30`,
[`docs/tasks/MCU-NRF52833.md`](../../docs/tasks/MCU-NRF52833.md)): a device
can start another one through it, at an exact time and while the processor sleeps.

## The block

There is one, at `0x4001_F000`.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000 + 0x8 n` | `enable` of group n | the channels of group n are enabled |
| `0x004 + 0x8 n` | `disable` of group n | they are disabled |
| `0x500` | `chen` | the channels that are enabled |
| `0x504` | `chenset` | a 1 enables a channel |
| `0x508` | `chenclr` | a 1 disables one |
| `0x510 + 0x8 n` | `eep` of channel n | the address of the event of channel n |
| `0x514 + 0x8 n` | `tep` of channel n | the address of its task |
| `0x800` to `0x814` | `chg0…5` | the channels of group n |
| `0x910` to `0x98c` | `fork0…31` | the address of the second task of channel n |

The expected reads in `expectations/` were derived from the product specification by hand, before a program ran. The model is `crates/semulith-board/src/nrf52833_ppi.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/nrf52_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `TASK-OTHER` | a write of another value than 1 to a task | starts nothing |
| `TASK-READ` | a read of a task | 0 |
| `ACCESS-OTHER` | a misaligned access, or not one of 32 bits | refused |
| `RESERVED` | an offset that the overview does not name | reads 0, ignores the write, and counts it |
| `OTHER-ADDRESS` | an end point with another address | keeps it. No event comes from there, and no task starts |
| `DISABLED-WAITING` | a channel that is disabled while its event waits | still starts its task |

## State and scope

The model holds the end points, the groups, the channels that are enabled, and the events that wait for the next cycle
([`state.sexp`](state.sexp)). It is told of every event of the chip and of each cycle of the 16 MHz clock, and says which tasks start.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 21 rules: 15 the product specification states, 6 that a board has to answer |
| `contract-obligations.sexp` | the same 21 as promises, each with a positive and a negative check in `crates/semulith-board/src/nrf52833_ppi/checks.rs` |
| `expectations/` | 7 steps in 1 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
