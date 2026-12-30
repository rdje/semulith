# DOSSIER — `atmega328p-reset-lab-v0` (EXPERIMENTAL)

**The resets and the watchdog** of Microchip's ATmega328P, the microcontroller of the Arduino UNO. Opened by `MCU-AVR.2` (`2026-12-30`,
[`docs/tasks/MCU-AVR.md`](../../docs/tasks/MCU-AVR.md)): what lets a
program begin anew, how it learns why, and what happens to a program that hangs.

## The block

Addresses among the data. IN and OUT reach `MCUSR` at `0x34`.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x054` | `mcusr` | why the chip was reset |
| `0x060` | `wdtcsr` | what the watchdog does, and when |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/atmega328p_reset.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/atmega328p_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `POWER-LEVEL` | the supply | is there from 1.4 V on, and until it is under 1.3 V |
| `SHORT-PULSE` | a short pulse | resets the chip |
| `BROWN-OUT-RESERVED` | the levels 0 to 3 | are 4.3 V |
| `FLAG-ONE` | a one that is written to a flag | changes nothing |
| `TOGETHER` | a source that comes second | leaves its flag too |
| `TIME-RESERVED` | 10 to 15 in WDP | are the longest time |
| `CHANGE-AGAIN` | the first store once more | starts the four cycles again |
| `CHANGE-TWICE` | a third store | changes neither WDE nor WDP |
| `COUNT-STOPPED` | the counter | stands still while the watchdog is stopped, and a reset sets it to 0 |
| `AT-ONCE` | the end of the time, and WDR | have their effect at once |

## State and scope

The model holds two registers, the counter of the watchdog, the cycles that are left for a store, and how the board has the pin and the supply
([`state.sexp`](state.sexp)). The levels are in millivolts, and the numbers are those of a typical chip.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 36 rules: 26 the data sheet states, 10 that a board has to answer |
| `contract-obligations.sexp` | the same 36 as promises, each with a positive and a negative check in `crates/semulith-board/src/atmega328p_reset/checks.rs` |
| `expectations/` | 21 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
