# DOSSIER — `rp2350-ticks-lab-v0` (EXPERIMENTAL)

The **tick generators** of Raspberry Pi's RP2350: six dividers of the reference clock. Opened by `MCU-RP2350.2` (`2026-12-31`,
[`docs/tasks/MCU-RP2350.md`](../../docs/tasks/MCU-RP2350.md)): the timers of the chip stand still until
a program starts their ticks.

## The block

Offsets from the block's base, which the chip puts at `0x4010_8000`. Each register is there three times more, at `+ 0x1000`, `+ 0x2000` and
`+ 0x3000`, where a write toggles, sets and clears single bits.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000 + 0xc n` | `ctrl` of group n | starts and stops group n, and says whether it runs |
| `0x004 + 0xc n` | `cycles` of group n | how many cycles of the reference clock a tick takes |
| `0x008 + 0xc n` | `count` of group n | how many of these remain |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/rp2350_ticks.rs`, and the rules that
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
| `START` | the first tick after a start | comes after a whole interval |
| `COUNT-STOPPED` | `COUNT` while no ticks are made | 0 |
| `ZERO` | a tick of 0 cycles | never comes |
| `CHANGE` | a write to `CYCLES` while ticks are made | begins a new interval |
| `AGAIN` | a write to `CTRL` that leaves `ENABLE` set | changes nothing |

## State and scope

The model holds the three registers of each group ([`state.sexp`](state.sexp)). What a timer does with a tick belongs to that timer. In the RP2040 one such
generator was a part of the watchdog (`rp2040-watchdog-lab-v0`), and it was started after a power-up. Here all six are stopped.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 20 rules: 11 the data sheet states, 9 that a board has to answer |
| `contract-obligations.sexp` | the same 20 as promises, each with a positive and a negative check in `crates/semulith-board/src/rp2350_ticks/checks.rs` |
| `expectations/` | 13 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
