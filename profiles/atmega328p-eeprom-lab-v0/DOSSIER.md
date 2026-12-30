# DOSSIER — `atmega328p-eeprom-lab-v0` (EXPERIMENTAL)

**The EEPROM** of Microchip's ATmega328P, the microcontroller of the Arduino UNO. Opened by `MCU-AVR.2` (`2026-12-30`,
[`docs/tasks/MCU-AVR.md`](../../docs/tasks/MCU-AVR.md)): how a program
keeps data over a time without a supply.

## The block

Addresses among the data. IN and OUT reach each at an address that is `0x20` lower.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x03e` | `gpior0` | for general use |
| `0x03f` | `eecr` | the strobes, the mode and the interrupt |
| `0x040` | `eedr` | the byte |
| `0x041` | `eearl` | the address, lower half |
| `0x042` | `eearh` | the address, upper half |
| `0x04a` | `gpior1` | for general use |
| `0x04b` | `gpior2` | for general use |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/atmega328p_eeprom.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/atmega328p_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `ADDRESS-START` | the address | is 0 after a reset |
| `READ-BIT` | EERE | reads 0 |
| `TIME-SPLIT` | to erase alone, or to write alone | takes 14400 cycles, which are 1.8 ms at 8 MHz |
| `WRITE-ONLY` | mode 2 | can only make zeros of ones |
| `MODE-RESERVED` | mode 3 | is the same as mode 0 |
| `BUSY-READ-HALT` | a read that is not possible | does not stop the processor |
| `BUSY-DATA` | a store to EEDR during a write | changes EEDR, and not the byte that is written |
| `BUSY-WRITE` | a second strobe | does nothing |
| `STROBE-ZERO` | a zero that is written to EEPE | does nothing |
| `KEY-ZERO` | a zero that is written to EEMPE | clears it |
| `KEY-WITH-STROBE` | a store of ones to EEMPE and EEPE | sets EEMPE |
| `KEY-AGAIN` | a second one that is written to EEMPE | starts the four cycles again |
| `READ-AND-WRITE` | both strobes in one store | write the byte and read none |
| `POWER-LOST` | a byte that was being written when the supply went | is 0xFF, unless its mode does not erase |

## State and scope

The model holds the bytes, the registers, the cycles that are left for the strobe, and the byte that is being written
([`state.sexp`](state.sexp)). The number of cycles for half of the work is not a rule of the chip, but a choice.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 37 rules: 23 the data sheet states, 14 that a board has to answer |
| `contract-obligations.sexp` | the same 37 as promises, each with a positive and a negative check in `crates/semulith-board/src/atmega328p_eeprom/checks.rs` |
| `expectations/` | 14 steps in 2 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
