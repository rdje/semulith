# DOSSIER — `atmega328p-comparator-lab-v0` (EXPERIMENTAL)

**The analog comparator** of Microchip's ATmega328P, the microcontroller of the Arduino UNO. Opened by `MCU-AVR.2` (`2026-12-30`,
[`docs/tasks/MCU-AVR.md`](../../docs/tasks/MCU-AVR.md)): how a program
learns which of two voltages is the higher one.

## The block

Addresses among the data. IN and OUT reach `ACSR` at `0x30`.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x050` | `acsr` | what is compared, the output and the flag |
| `0x07f` | `didr1` | the pins that are cut off from their port |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/atmega328p_comparator.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/atmega328p_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `EXACT` | the comparator | makes no error, and needs no time |
| `OFF-OUTPUT` | a comparator without power | has the output 0 |
| `MODE-RESERVED` | ACIS at 1 | has no event |
| `FLAG-TIME` | ACI | is set in the cycle in which ACO changes |
| `FLAG-TOGETHER` | an event in the cycle of a one written to ACI | wins |
| `CHANGE` | a change of ACIS | is no event |
| `START` | the first cycle after a reset | gives ACO its value, and is no event |

## State and scope

The model holds two registers, a flag, and the last two answers
([`state.sexp`](state.sexp)). It gets the voltages in each cycle, and has no error of its own.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 20 rules: 13 the data sheet states, 7 that a board has to answer |
| `contract-obligations.sexp` | the same 20 as promises, each with a positive and a negative check in `crates/semulith-board/src/atmega328p_comparator/checks.rs` |
| `expectations/` | 10 steps in 2 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
