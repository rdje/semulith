# DOSSIER — `rp2350-xosc-lab-v0` (EXPERIMENTAL)

The **crystal oscillator** of Raspberry Pi's RP2350. Opened by `MCU-RP2350.2` (`2026-12-31`,
[`docs/tasks/MCU-RP2350.md`](../../docs/tasks/MCU-RP2350.md)): a program for this chip starts it soon after
the resets, since both PLLs multiply its clock.

## The block

Offsets from the block's base, which the chip puts at `0x4004_8000`. Each register is there three times more, at `+ 0x1000`, `+ 0x2000` and
`+ 0x3000`, where a write toggles, sets and clears single bits.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `ctrl` | the switch and the range |
| `0x004` | `status` | whether the clock is stable, a bad write, whether it is switched on, and the range |
| `0x008` | `dormant` | the pause |
| `0x00c` | `startup` | the delay after a start |
| `0x010` | `count` | a counter that goes down with the crystal |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/rp2350_xosc.rs`, and the rules that
all devices of the RP2040 and the RP2350 share are in `crates/semulith-board/src/rp2040_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `ALIAS-READ` | a read at one of the three other places | an ordinary read |
| `ACCESS-OTHER` | a misaligned access, or one of more than 32 bits | refused |
| `RESERVED` | an offset that the map does not name | reads 0, ignores the write, and counts it |
| `RESERVED-BITS` | the reserved bits | read 0 and ignore writes |
| `CTRL-READ` | what `CTRL` reads after an invalid value | what was written |
| `FLAG-PLACE` | a write to `STATUS` at one of the three other places | a 1 in the data clears `BADWRITE` there too |
| `RANGE-START` | the range after a power-up | the first one, 1 to 15 MHz |
| `ENABLED-PAUSED` | `ENABLED` during a pause | stays set |
| `DELAY-CHANGED` | a write to `STARTUP` after the start | the swings since the start are compared with the new delay; a stable clock stays stable |
| `OUTPUT-EARLY` | the clock before it is stable | there is none |
| `START-AGAIN` | a second start of an oscillator that runs | nothing; the delay goes on |
| `WAKE-READ` | `DORMANT` after an event has ended the pause | reads `WAKE` |
| `COUNT-UNSTABLE` | the counter before the clock is stable, and without one | it counts every swing |
| `COUNT-NEW` | a write to a count that is running | the new value counts, and 0 ends it |

## State and scope

The model holds what a program has written and what of it counts, and the swings after a start until there have been enough
([`state.sexp`](state.sexp)). It does not know how fast the crystal is.

## Beside the RP2040

The block has the registers of `rp2040-xosc-lab-v0`, and a program for the one chip can go wrong on the other:

| What | RP2040 | RP2350 |
| --- | --- | --- |
| a code that is not known in `ENABLE` | starts the oscillator | leaves it as it is |
| the range | fixed, 1 to 15 MHz | one of four, up to 100 MHz |
| `COUNT` | 8 bits at `0x1C`, and reads what remains | 16 bits at `0x10`, reads 1 or 0, and counts at least 4 |

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 36 rules: 22 the data sheet states, 14 that a board has to answer |
| `contract-obligations.sexp` | the same 36 as promises, each with a positive and a negative check in `crates/semulith-board/src/rp2350_xosc/checks.rs` |
| `expectations/` | 22 steps in 2 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
