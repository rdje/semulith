# DOSSIER — `nrf52833-clock-lab-v0` (EXPERIMENTAL)

The **clock control** (CLOCK) of Nordic's nRF52833, the chip of the micro:bit V2. Opened by `MCU-NRF52833.2` (`2026-12-30`,
[`docs/tasks/MCU-NRF52833.md`](../../docs/tasks/MCU-NRF52833.md)): a program starts
the crystal before it uses the radio, and the slow clock before it uses the real-time counter.

## The block

The clock control stands at `0x4000_0000`. It shares its 4 KiB of addresses, its interrupt and the two registers INTENSET and INTENCLR
with the power control, and each of the two has its own bits there.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `hfclkstart` | starts the crystal of the fast clock |
| `0x004` | `hfclkstop` | stops it |
| `0x008` | `lfclkstart` | starts the slow clock |
| `0x00c` | `lfclkstop` | stops it |
| `0x010` | `cal` | calibrates the RC oscillator |
| `0x014` | `ctstart` | starts the calibration timer |
| `0x018` | `ctstop` | stops it |
| `0x100` | `hfclkstarted` | the crystal of the fast clock runs |
| `0x104` | `lfclkstarted` | the slow clock has its source |
| `0x10c` | `done` | the calibration is over |
| `0x110` | `ctto` | the calibration timer is over |
| `0x128` | `ctstarted` | it has begun |
| `0x12c` | `ctstopped` | it has been stopped |
| `0x304` | `intenset` | a 1 lets an event interrupt |
| `0x308` | `intenclr` | a 1 ends that |
| `0x408` | `hfclkrun` | the crystal of the fast clock was started |
| `0x40c` | `hfclkstat` | what gives the fast clock |
| `0x414` | `lfclkrun` | the slow clock was started |
| `0x418` | `lfclkstat` | what gives the slow clock |
| `0x41c` | `lfclksrccopy` | the source of the last start |
| `0x518` | `lfclksrc` | the source of the next start |
| `0x528` | `hfxodebounce` | the time that the fast crystal settles |
| `0x52c` | `lfxodebounce` | the time that the slow one needs |
| `0x538` | `ctiv` | the interval of the calibration timer |
| `0x55c` | `traceconfig` | the trace port |

The expected reads in `expectations/` were derived from the product specification by hand, before a program ran. The model is `crates/semulith-board/src/nrf52833_clock.rs`, and the rules that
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
| `FAST-POWER-UP` | the time that the crystal of the fast clock needs to power up | the board says it |
| `SETTLE-ZERO` | 0 in `HFXODEBOUNCE` | no time at all |
| `SETTLE-LATE` | another time while a crystal starts | counts from the next start on |
| `START-AGAIN` | a second start | makes the event at once if the clock runs, and nothing while it starts |
| `STOP-EARLY` | a stop before the end of a start | no event |
| `RUN-END` | `HFCLKRUN` and `LFCLKRUN` after a stop | 0 |
| `FAST-INTERNAL` | `HFCLKSTAT` without the crystal | 0 |
| `RC-TIME` | the start of the RC oscillator | always the typical time, 1 ms |
| `SYNTH-TIME` | the start of the clock that is made from the fast one | at once |
| `OUTSIDE-TIME` | the start with a signal from outside | takes as long as with a crystal |
| `SOURCE-OTHER` | a source that the table forbids | the field for the source counts alone, and 3 starts nothing |
| `SOURCE-LATE` | another source while the clock runs | counts from the next start on |
| `RATE-ERROR` | the rates of the oscillators | exactly the nominal ones |
| `SWITCH` | the period at a switch | goes on |
| `NEEDED-RESET` | the clock of the watchdog at a reset that spares it | goes on |
| `CAL-TIME` | the time of a calibration | 16 ms |
| `CAL-WITHOUT` | a calibration without both oscillators | does not begin |
| `CAL-AGAIN` | a second `CAL` | nothing |
| `CAL-END` | a calibration that loses an oscillator | ends without its event |
| `TIMER-AGAIN` | a second `CTSTART` | leaves the count |
| `TIMER-DELAY` | the answer to `CTSTART` and `CTSTOP` | comes with the next period of the slow clock |
| `TIMER-CLOCK` | the clock of the calibration timer | the slow clock, and the timer waits while it stands |
| `TIMER-ZERO` | 0 in `CTIV` | over as soon as it begins |

## State and scope

The model holds the three oscillators with the time that each still needs, the settings, how far the period of the slow clock is, the
calibration and its timer ([`state.sexp`](state.sexp)). It is told of each cycle of 16 MHz, and gives the edges of the slow clock to the real-time counter and
the watchdog.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 61 rules: 31 the product specification states, 30 that a board has to answer |
| `contract-obligations.sexp` | the same 61 as promises, each with a positive and a negative check in `crates/semulith-board/src/nrf52833_clock/checks.rs` |
| `expectations/` | 18 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
