# DOSSIER — `atmega328p-port-lab-v0` (EXPERIMENTAL)

A **port** of Microchip's ATmega328P, the microcontroller of the Arduino UNO. Opened by `MCU-AVR.2` (`2026-12-30`,
[`docs/tasks/MCU-AVR.md`](../../docs/tasks/MCU-AVR.md)): up to eight pins
that a program drives and reads. The board's lamp hangs on one of them.

## The block

Distances from the first register of a port, which is at `0x23` among the data for port B, `0x26` for port C and `0x29` for port D.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `pinx` | how the pins stand; a one that is written toggles the bit in PORTx |
| `0x001` | `ddrx` | the pins that are outputs |
| `0x002` | `portx` | the levels of the outputs, and the pull-ups of the inputs |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/atmega328p_port.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/atmega328p_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `TAKEN-KEEPS` | a store for a pin that the chip needs for itself | is kept |
| `PIN-RESET` | `PINx` right after a reset | reads 0 |
| `FLOATING` | a pin that nothing drives and nothing pulls | reads 0 |
| `AGAINST` | a pin that two drive against each other | has the chip's level |

## State and scope

The model holds the two registers that a program writes, the same two as the pins have them, and what the synchronizer has seen
([`state.sexp`](state.sexp)). It is told what the devices of the chip decide and what is connected outside.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 23 rules: 19 the data sheet states, 4 that a board has to answer |
| `contract-obligations.sexp` | the same 23 as promises, each with a positive and a negative check in `crates/semulith-board/src/atmega328p_port/checks.rs` |
| `expectations/` | 16 steps in 4 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
