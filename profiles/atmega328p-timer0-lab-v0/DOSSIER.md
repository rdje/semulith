# DOSSIER — `atmega328p-timer0-lab-v0` (EXPERIMENTAL)

**Timer 0** of Microchip's ATmega328P, the microcontroller of the Arduino UNO. Opened by `MCU-AVR.2` (`2026-12-30`,
[`docs/tasks/MCU-AVR.md`](../../docs/tasks/MCU-AVR.md)): a counter
of eight bits that measures time, interrupts the program, and makes pulses at two pins.

## The block

Addresses among the data. IN and OUT reach all but `TIMSK0`, at `0x20` less.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x035` | `tifr0` | the flags: the overflow and the two matches |
| `0x044` | `tccr0a` | what the outputs do, and a part of the mode |
| `0x045` | `tccr0b` | forced matches, the rest of the mode, and the clock |
| `0x046` | `tcnt0` | the counter |
| `0x047` | `ocr0a` | a value to compare with; TOP in three of the modes |
| `0x048` | `ocr0b` | a second value |
| `0x06e` | `timsk0` | the interrupts that are enabled |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/atmega328p_timer0.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/atmega328p_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `PHASE-TIME` | when exactly `TOV0` is set in the modes with two slopes | when the counter leaves 0 |
| `RESERVED-MODES` | the modes 4 and 6 | are the modes 0 and 2 |
| `BLOCK-TOP` | a blocked match where `OCR0A` is TOP | does not end the round |
| `SWITCH` | a compare value that waits when the mode is left | takes effect |
| `RESERVED-OUTPUT` | 1 for the second output, in the modes for pulses | leaves the pin to its port |
| `ABOVE-TOP` | a counter above TOP, or a compare value | the counter goes on to 255 and to 0, and the pulse does not end |
| `TOP-ZERO` | mode 5 with `OCR0A` at 0 | the counter stays at 0, and the outputs are as at TOP |
| `SET-AND-CLEAR` | a flag that is cleared while an event sets it | is set |

## State and scope

The model holds seven registers, the two compare values in effect, the direction of the counter, both outputs, and whether the next match is
blocked ([`state.sexp`](state.sexp)). The counter itself is in `crates/semulith-board/src/atmega328p_timer.rs`, for all three timers of the chip.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 38 rules: 30 the data sheet states, 8 that a board has to answer |
| `contract-obligations.sexp` | the same 38 as promises, each with a positive and a negative check in `crates/semulith-board/src/atmega328p_timer0/checks.rs` |
| `expectations/` | 23 steps in 4 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
