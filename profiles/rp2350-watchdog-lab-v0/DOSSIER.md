# DOSSIER — `rp2350-watchdog-lab-v0` (EXPERIMENTAL)

The **watchdog** of Raspberry Pi's RP2350. Opened by `MCU-RP2350.2` (`2026-12-31`,
[`docs/tasks/MCU-RP2350.md`](../../docs/tasks/MCU-RP2350.md)): a
counter that resets the chip unless a program keeps it from reaching 0. The start code of the chip looks into its scratch registers before it does
anything else.

## The block

Offsets from the block's base, which the chip puts at `0x400D_8000`. Each register is there three times more, at `+ 0x1000`, `+ 0x2000` and
`+ 0x3000`, where a write toggles, sets and clears single bits.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `ctrl` | the counter, and what starts, pauses and triggers |
| `0x004` | `load` | a new value of the counter |
| `0x008` | `reason` | why the last reset came |
| `0x00c` | `scratch0` | free, and left alone unless the whole chip is reset |
| `0x010` | `scratch1` | free, and left alone unless the whole chip is reset |
| `0x014` | `scratch2` | free, and left alone unless the whole chip is reset |
| `0x018` | `scratch3` | free, and left alone unless the whole chip is reset |
| `0x01c` | `scratch4` | free, and left alone unless the whole chip is reset |
| `0x020` | `scratch5` | free, and left alone unless the whole chip is reset |
| `0x024` | `scratch6` | free, and left alone unless the whole chip is reset |
| `0x028` | `scratch7` | free, and left alone unless the whole chip is reset |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/rp2350_watchdog.rs`, and the rules that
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
| `WRITE-ONLY` | a read of `LOAD` | 0, and counted |
| `WRITE-PLACE` | a write to `LOAD` at another place | is taken as it is |
| `FIRE-ZERO` | a counter of 0 when the watchdog is enabled | the next tick asks for a reset |
| `REASON-CHIP` | `REASON` after the watchdog has reset the whole chip | 0 |
| `AFTER` | `CTRL` after the watchdog has reset less than the whole chip | holds what a power-up leaves in it |

## State and scope

The model holds the counter, the reason for the last reset, and eight words that survive most resets ([`state.sexp`](state.sexp)). It is told how
many ticks have come, and it says when a reset is asked for. How far that reset reaches, three other blocks say, so whoever composes the chip tells
the model if it was the whole chip.

## Beside the RP2040

| What | RP2040 | RP2350 |
| --- | --- | --- |
| a tick takes from the counter | two, by the erratum RP2040-E1 | one |
| the longest time | 8.4 seconds | 16.8 seconds |
| the tick generator, `TICK` at `0x2C` | in this block | a block of its own, and nothing at `0x2C` |
| a reset by the watchdog reaches | the parts of a chip that a program chooses | these, or the whole chip, and then the scratch registers are lost |
| a debugger that resets a processor | is not mentioned | clears `REASON` |

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 27 rules: 18 the data sheet states, 9 that a board has to answer |
| `contract-obligations.sexp` | the same 27 as promises, each with a positive and a negative check in `crates/semulith-board/src/rp2350_watchdog/checks.rs` |
| `expectations/` | 9 steps in 2 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
