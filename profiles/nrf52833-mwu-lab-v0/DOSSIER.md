# DOSSIER — `nrf52833-mwu-lab-v0` (EXPERIMENTAL)

The **memory watch unit** (MWU) of Nordic's nRF52833, the chip of the micro:bit V2. Opened by `MCU-NRF52833.2` (`2026-12-31`,
[`docs/tasks/MCU-NRF52833.md`](../../docs/tasks/MCU-NRF52833.md)): Nordic's library for
the radio protects its own memory and devices with it, so a program with this library does not start without the unit.

## The block

The unit has the 4 KiB from `0x4002_0000` on, and the interrupt 32.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x100 + 0x8 n` | `region_wa` of region n | a write in region n |
| `0x104 + 0x8 n` | `region_ra` of region n | a read in region n |
| `0x160 + 0x8 n` | `pregion_wa` of region n | a write in fixed region n |
| `0x164 + 0x8 n` | `pregion_ra` of region n | a read in fixed region n |
| `0x300` | `inten` | the events that interrupt |
| `0x304` | `intenset` | a 1 lets an event interrupt |
| `0x308` | `intenclr` | a 1 ends that |
| `0x320` | `nmien` | the events that request the NMI |
| `0x324` | `nmienset` | a 1 lets an event request it |
| `0x328` | `nmienclr` | a 1 ends that |
| `0x400 + 0x8 n` | `substatwa` of region n | the parts of fixed region n that were written |
| `0x404 + 0x8 n` | `substatra` of region n | the parts of it that were read |
| `0x510` | `regionen` | what is watched, a bit for each event |
| `0x514` | `regionenset` | a 1 begins to watch |
| `0x518` | `regionenclr` | a 1 ends that |
| `0x600 + 0x10 n` | `start` of region n | the first byte of region n |
| `0x604 + 0x10 n` | `end` of region n | its last byte |
| `0x6c0 + 0x10 n` | `fixed_start` of region n | reserved |
| `0x6c4 + 0x10 n` | `fixed_end` of region n | reserved |
| `0x6c8 + 0x10 n` | `subs` of region n | the parts of fixed region n that count |

The expected reads in `expectations/` were derived from the product specification by hand, before a program ran. The model is `crates/semulith-board/src/nrf52833_mwu.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/nrf52_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `EVENT-OTHER` | a write of another value than 0 to an event | is ignored |
| `INTERRUPT-END` | the end of a request | with the store that clears its event or disables it |
| `ACCESS-OTHER` | a misaligned access, or not one of 32 bits | refused |
| `RESERVED` | an offset that the overview does not name | reads 0, ignores the write, and counts it |
| `RESERVED-BITS` | the reserved bits | read 0 and ignore writes |
| `DEBUGGER` | an access of a debugger | makes no event |
| `FETCH` | an instruction that is fetched | is a read |
| `PARTLY` | an access that is partly in a region | makes its event |
| `BACKWARD` | a region whose END is before its START | has no byte |
| `LATE` | a region that is no longer watched when its event is due | the event comes |
| `NMI-BOTH` | an event that is enabled for both interrupts | requests both |

## State and scope

The model holds the registers, and what the processor has touched in the last two cycles ([`state.sexp`](state.sexp)). The chip tells it of each
access. It says whether the unit requests its own interrupt or the NMI, and which events have happened for the interconnect.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 38 rules: 27 the product specification states, 11 that a board has to answer |
| `contract-obligations.sexp` | the same 38 as promises, each with a positive and a negative check in `crates/semulith-board/src/nrf52833_mwu/checks.rs` |
| `expectations/` | 10 steps in 2 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
