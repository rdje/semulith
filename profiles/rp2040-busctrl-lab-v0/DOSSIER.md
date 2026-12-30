# DOSSIER — `rp2040-busctrl-lab-v0` (EXPERIMENTAL)

The **arbiters of the bus** of Raspberry Pi's RP2040. Opened by `MCU-RP2040.2` (`2026-12-30`,
[`docs/tasks/MCU-RP2040.md`](../../docs/tasks/MCU-RP2040.md)): what
decides when both processors and the DMA controller want the same memory. A program that must not be late raises its priority here.

## The block

Offsets from the block's base, which the chip puts at `0x4003_0000`. Each register is there three times more, at `+ 0x1000`, `+ 0x2000` and
`+ 0x3000`, where a write toggles, sets and clears single bits.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `bus_priority` | which masters come first |
| `0x004` | `bus_priority_ack` | whether all arbiters know that |
| `0x008` | `perfctr0` | counter 0 |
| `0x00c` | `perfsel0` | the event that counter 0 counts |
| `0x010` | `perfctr1` | counter 1 |
| `0x014` | `perfsel1` | the event that counter 1 counts |
| `0x018` | `perfctr2` | counter 2 |
| `0x01c` | `perfsel2` | the event that counter 2 counts |
| `0x020` | `perfctr3` | counter 3 |
| `0x024` | `perfsel3` | the event that counter 3 counts |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/rp2040_busctrl.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/rp2040_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `ALIAS-READ` | a read at one of the three other places | an ordinary read |
| `ACCESS-OTHER` | a misaligned access, or one of more than 32 bits | refused |
| `RESERVED` | an offset that the map does not name | reads 0, ignores the write, and counts it |
| `RESERVED-BITS` | the reserved bits | read 0 and ignore writes |
| `TURN-FIRST` | the first turn | is processor 0's, then come processor 1 and the DMA controller, reading before writing |
| `ACK-TIME` | new priorities | count at once, and are acknowledged after a cycle |
| `CLEAR-ALIAS` | a write to a counter at any of its places | clears it |
| `NO-EVENT` | a selection without an event | counts nothing |
| `SELECT-KEEPS` | a new selection | leaves the counter as it is |

## State and scope

The model holds the registers, and for each of ten ports who had it last and who waits ([`state.sexp`](state.sexp)). Whoever drives the bus asks it
once for each access.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 24 rules: 15 the data sheet states, 9 that a board has to answer |
| `contract-obligations.sexp` | the same 24 as promises, each with a positive and a negative check in `crates/semulith-board/src/rp2040_busctrl/checks.rs` |
| `expectations/` | 10 steps in 2 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
