# DOSSIER — `rp2350-resets-lab-v0` (EXPERIMENTAL)

The **reset controller** of Raspberry Pi's RP2350. Opened by `MCU-RP2350.2` (`2026-12-31`,
[`docs/tasks/MCU-RP2350.md`](../../docs/tasks/MCU-RP2350.md)): every program for this chip begins here, since the pins, the timers and the serial
ports stand still until it lets them go.

## The block

Offsets from the block's base, which the chip puts at `0x4002_0000`. Each register is there three times more, at `+ 0x1000`, `+ 0x2000` and
`+ 0x3000`, where a write toggles, sets and clears single bits.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `reset` | which parts are held in reset |
| `0x004` | `wdsel` | which parts the watchdog resets |
| `0x008` | `reset_done` | which parts are out of reset |

The block does what that of the RP2040 does (`rp2040-resets-lab-v0`). It has four parts more, and the parts have other bits. A program that was
built for the other chip lets go the wrong ones.

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/rp2350_resets.rs`, and the rules that
all devices of the two chips share are in `crates/semulith-board/src/rp2040_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `ALIAS-READ` | a read at one of the three other places | an ordinary read |
| `ACCESS-OTHER` | a misaligned access, or one of more than 32 bits | refused |
| `RESERVED` | an offset that the map does not name | reads 0, ignores the write, and counts it |
| `RESERVED-BITS` | the reserved bits | read 0 and ignore writes |
| `DONE-DELAY` | when a part that was let go is out of reset | at once |
| `WATCHDOG-HELD` | whether a part stays held after the watchdog has reset it | it does, until a program lets it go |
| `WATCHDOG-SELECT` | `WDSEL` after the watchdog has fired | as it was |

## State and scope

The model holds the two registers that can be written ([`state.sexp`](state.sexp)). What a part does when it is reset belongs to that part.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 17 rules: 10 the data sheet states, 7 that a board has to answer |
| `contract-obligations.sexp` | the same 17 as promises, each with a positive and a negative check in `crates/semulith-board/src/rp2350_resets/checks.rs` |
| `expectations/` | 13 steps in 2 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
