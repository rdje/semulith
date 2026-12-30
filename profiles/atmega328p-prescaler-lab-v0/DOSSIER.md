# DOSSIER — `atmega328p-prescaler-lab-v0` (EXPERIMENTAL)

The **prescaler** of two timers of Microchip's ATmega328P, the microcontroller of the Arduino UNO. Opened by `MCU-AVR.2` (`2026-12-30`,
[`docs/tasks/MCU-AVR.md`](../../docs/tasks/MCU-AVR.md)): timers 0
and 1 count its cycles, every one of them, some of them, or the edges of a pin.

## The block

The one register, by its address among the data. IN and OUT reach it at `0x23`.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x043` | `gtccr` | sets the prescalers back, and can hold them |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/atmega328p_prescaler.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/atmega328p_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `PHASE` | how long after a reset the first clock comes | after N cycles |
| `HOLD-DIRECT` | a timer without the prescaler, while it is held | goes on |
| `SHORT-PULSE` | a pulse that is shorter than a cycle | is seen if the clock samples it |

## State and scope

The model holds one register, a counter of ten bits, and three samples of each of two pins ([`state.sexp`](state.sexp)). It is told how
the pins stand, and each timer asks with what it has chosen.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 18 rules: 15 the data sheet states, 3 that a board has to answer |
| `contract-obligations.sexp` | the same 18 as promises, each with a positive and a negative check in `crates/semulith-board/src/atmega328p_prescaler/checks.rs` |
| `expectations/` | 14 steps in 4 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
