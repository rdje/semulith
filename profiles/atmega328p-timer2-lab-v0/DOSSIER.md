# DOSSIER — `atmega328p-timer2-lab-v0` (EXPERIMENTAL)

**Timer 2** of Microchip's ATmega328P, the microcontroller of the Arduino UNO. Opened by `MCU-AVR.2` (`2026-12-30`,
[`docs/tasks/MCU-AVR.md`](../../docs/tasks/MCU-AVR.md)): the counter of timer 0,
which can run on a watch crystal while the chip sleeps, and wake it.

## The block

Addresses among the data. IN, OUT, SBI and CBI reach only `TIFR2`, at `0x20` less.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x037` | `tifr2` | the flags: the overflow and the two matches |
| `0x070` | `timsk2` | the interrupts that are enabled |
| `0x0b0` | `tccr2a` | what the outputs do, and a part of the mode |
| `0x0b1` | `tccr2b` | forced matches, the rest of the mode, and the rate |
| `0x0b2` | `tcnt2` | the counter |
| `0x0b3` | `ocr2a` | a value to compare with; TOP in three of the modes |
| `0x0b4` | `ocr2b` | a second value |
| `0x0b6` | `assr` | what the timer runs on, and which stores wait |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/atmega328p_timer2.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/atmega328p_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `AS-TIMER-0` | the points that are open for timer 0 | are answered as there |
| `PHASE` | how long after a reset the first clock comes | after N edges |
| `CHANGE` | the registers after a change of `AS2` | keep their contents, and a store that waits takes effect at once |
| `BUSY-WRITE` | a second store while the first one waits | replaces it, and waits for two edges itself |
| `TOGETHER` | the order of stores that wait for the same edge | is that in which they were written |
| `NO-MATCH-OTHER` | the other compare register while a store waits | matches |
| `SET-BACK-TIME` | when the prescaler is set back on the crystal | with the next edge |

## State and scope

The model holds a timer 0 with the registers in other places, a prescaler, five stores that can wait for the crystal, the counter as a program reads
it, and the flags on their way to the program ([`state.sexp`](state.sexp)).

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 29 rules: 22 the data sheet states, 7 that a board has to answer |
| `contract-obligations.sexp` | the same 29 as promises, each with a positive and a negative check in `crates/semulith-board/src/atmega328p_timer2/checks.rs` |
| `expectations/` | 23 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
