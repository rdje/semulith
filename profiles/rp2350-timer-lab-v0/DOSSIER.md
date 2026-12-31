# DOSSIER — `rp2350-timer-lab-v0` (EXPERIMENTAL)

A **timer** of Raspberry Pi's RP2350, which has two of them. Opened by `MCU-RP2350.2` (`2026-12-31`,
[`docs/tasks/MCU-RP2350.md`](../../docs/tasks/MCU-RP2350.md)): a
clock that counts microseconds, and wakes a program at a time it has asked for. The C library of the chip takes its time from the first one.

## The block

Offsets from the block's base, which the chip puts at `0x400B_0000` for the first one and at `0x400B_8000` for the second. Each register is there three times more, at `+ 0x1000`, `+ 0x2000` and
`+ 0x3000`, where a write toggles, sets and clears single bits.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `timehw` | the upper half of a new time |
| `0x004` | `timelw` | its lower half |
| `0x008` | `timehr` | the upper half of the time, after a read of the lower one |
| `0x00c` | `timelr` | the lower half |
| `0x010` | `alarm0` | the time of the alarm 0 |
| `0x014` | `alarm1` | the time of the alarm 1 |
| `0x018` | `alarm2` | the time of the alarm 2 |
| `0x01c` | `alarm3` | the time of the alarm 3 |
| `0x020` | `armed` | the alarms that are armed |
| `0x024` | `timerawh` | the upper half as it is |
| `0x028` | `timerawl` | the lower half as it is |
| `0x02c` | `dbgpause` | pauses while a processor is debugged |
| `0x030` | `pause` | a pause |
| `0x034` | `locked` | a lock until the next reset |
| `0x038` | `source` | what the time counts |
| `0x03c` | `intr` | the alarms that have fired |
| `0x040` | `inte` | which of them interrupt |
| `0x044` | `intf` | interrupts without an alarm |
| `0x048` | `ints` | the interrupts |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/rp2350_timer.rs`, and the rules that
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
| `OVERFLOW` | the time after the last number of 64 bits | is 0 |
| `LATCH-AGAIN` | two reads of `TIMELR` in a row | the second one keeps the upper half anew |
| `SET-ALONE` | a write to `TIMEHW` alone | takes the lower half that was written last, or 0 |
| `WRITE-ONLY` | a read of `TIMEHW` or `TIMELW` | 0, and counted |
| `WRITE-PLACE` | a write to one of these at another place | is taken as it is |
| `FIRE-NOW` | an alarm for the present time | fires at once |
| `FLAG-PLACE` | a write to a flag at another place | a 1 in the data clears it there too |
| `LOCKED-SCOPE` | what the lock covers | every register: the alarms, the pauses and the interrupts too |
| `LOCKED-ANSWER` | a write to a locked timer | is ignored, without an error |

## State and scope

The model holds the time, the halves of it that wait for a second access, the alarms, the lock and the source ([`state.sexp`](state.sexp)). It is told
how many ticks and cycles have passed and which processor is in debug mode, and it says which of its four lines request an interrupt.

## Beside the RP2040

The timer of the RP2040 is inside this one, as the same code. New are `LOCKED` at `0x34` and `SOURCE` at `0x38`, so the four registers of the interrupts
stand 8 bytes further: `INTR` is at `0x3C`, and what a program for the first Pico writes to clear an interrupt, a 1 to `0x34`, locks this timer. There
are two of these blocks, and each gets its ticks from a generator of its own.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 37 rules: 24 the data sheet states, 13 that a board has to answer |
| `contract-obligations.sexp` | the same 37 as promises, each with a positive and a negative check in `crates/semulith-board/src/rp2350_timer/checks.rs` |
| `expectations/` | 19 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
