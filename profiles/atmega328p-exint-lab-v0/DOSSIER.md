# DOSSIER — `atmega328p-exint-lab-v0` (EXPERIMENTAL)

The **external interrupts** of Microchip's ATmega328P, the microcontroller of the Arduino UNO. Opened by `MCU-AVR.2` (`2026-12-30`,
[`docs/tasks/MCU-AVR.md`](../../docs/tasks/MCU-AVR.md)): a button or a
sensor at a pin interrupts the program or wakes the chip. Two lines have an interrupt of their own, and 23 pins share three.

## The block

Addresses among the data. `PCIFR`, `EIFR` and `EIMSK` can also be reached with IN, OUT, SBI and CBI, at `0x20` less.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x03b` | `pcifr` | the flags of the three groups |
| `0x03c` | `eifr` | the flags of the two lines |
| `0x03d` | `eimsk` | the lines that interrupt |
| `0x068` | `pcicr` | the groups that interrupt |
| `0x069` | `eicra` | what each line is watched for, in two bits |
| `0x06b` | `pcmsk0` | the pins that are watched, of the first group |
| `0x06c` | `pcmsk1` | of the second |
| `0x06d` | `pcmsk2` | and of the third |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/atmega328p_exint.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/atmega328p_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `SHORT-PULSE` | a pulse that is shorter than a cycle | is seen if the clock samples it |
| `EDGE-TIME` | how long after its edge the flag of a line is set | with the end of the same cycle |
| `SET-AND-CLEAR` | a flag that is cleared while an event sets it | is set |
| `SENSE-CHANGE` | a write to `EICRA` | sets no flag |
| `WAKE-EDGE` | an edge on a line while the chip sleeps deeply | wakes it |
| `HALFWAY` | a change that is halfway to its flag when the clock stops | wakes the chip at once |

## State and scope

The model holds eight registers, the pins as the clock last sampled them, and two stages between the change of a pin and its flag
([`state.sexp`](state.sexp)). It is told how the pins stand, whoever drives them.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 27 rules: 21 the data sheet states, 6 that a board has to answer |
| `contract-obligations.sexp` | the same 27 as promises, each with a positive and a negative check in `crates/semulith-board/src/atmega328p_exint/checks.rs` |
| `expectations/` | 23 steps in 4 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
