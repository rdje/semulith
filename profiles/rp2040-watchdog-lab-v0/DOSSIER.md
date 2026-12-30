# DOSSIER — `rp2040-watchdog-lab-v0` (EXPERIMENTAL)

The **watchdog** of Raspberry Pi's RP2040. Opened by `MCU-RP2040.2` (`2026-12-30`,
[`docs/tasks/MCU-RP2040.md`](../../docs/tasks/MCU-RP2040.md)): a
counter that resets the chip unless a program keeps it from reaching 0. It also makes the tick from which the timer has its microseconds, so that no
program has a sense of time without this block.

## The block

Offsets from the block's base, which the chip puts at `0x4005_8000`. Each register is there three times more, at `+ 0x1000`, `+ 0x2000` and
`+ 0x3000`, where a write toggles, sets and clears single bits.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `ctrl` | the counter, and what starts, pauses and triggers |
| `0x004` | `load` | a new value of the counter |
| `0x008` | `reason` | why the last reset came |
| `0x00c` | `scratch0` | free, and left alone by a reset of the watchdog |
| `0x010` | `scratch1` | free, and left alone by a reset of the watchdog |
| `0x014` | `scratch2` | free, and left alone by a reset of the watchdog |
| `0x018` | `scratch3` | free, and left alone by a reset of the watchdog |
| `0x01c` | `scratch4` | free, and left alone by a reset of the watchdog |
| `0x020` | `scratch5` | free, and left alone by a reset of the watchdog |
| `0x024` | `scratch6` | free, and left alone by a reset of the watchdog |
| `0x028` | `scratch7` | free, and left alone by a reset of the watchdog |
| `0x02c` | `tick` | the tick generator |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/rp2040_watchdog.rs`, and the rules that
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
| `TICK-ZERO` | a tick of 0 cycles | never comes |
| `TICK-CHANGE` | a write to `TICK` | begins a new interval |
| `TICK-STOPPED` | `COUNT` while no ticks are made | 0 |
| `WRITE-ONLY` | a read of `LOAD` | 0, and counted |
| `WRITE-PLACE` | a write to `LOAD` at another place | is taken as it is |
| `FIRE-ZERO` | a counter of 0 when the watchdog is enabled | the next tick resets the chip |
| `AFTER` | `CTRL` and `TICK` after a reset by the watchdog | hold what a power-up leaves in them |

## State and scope

The model holds the counter, the tick generator and eight words that survive a reset ([`state.sexp`](state.sexp)). It is given each cycle of the
reference clock, and it says when a tick comes and when the chip is to be reset.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 32 rules: 21 the data sheet states, 11 that a board has to answer |
| `contract-obligations.sexp` | the same 32 as promises, each with a positive and a negative check in `crates/semulith-board/src/rp2040_watchdog/checks.rs` |
| `expectations/` | 12 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
