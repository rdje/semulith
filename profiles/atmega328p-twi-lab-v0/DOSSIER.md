# DOSSIER — `atmega328p-twi-lab-v0` (EXPERIMENTAL)

**The two-wire serial interface**, also called I2C, of Microchip's ATmega328P, the microcontroller of the Arduino UNO. Opened by `MCU-AVR.2` (`2026-12-30`,
[`docs/tasks/MCU-AVR.md`](../../docs/tasks/MCU-AVR.md)): how chips
on a bus of two wires call each other and exchange bytes.

## The block

Addresses among the data. No register has an address for IN and OUT.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x0b8` | `twbr` | the rate |
| `0x0b9` | `twsr` | what has happened, and the scale of the rate |
| `0x0ba` | `twar` | the own address |
| `0x0bb` | `twdr` | the byte |
| `0x0bc` | `twcr` | what comes next |
| `0x0bd` | `twamr` | which bits of the address count |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/atmega328p_twi.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/atmega328p_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `HALVES` | SCL | is low for half of its period and high for the other half |
| `RATE-CHANGE` | another rate | counts from the next half on |
| `START-TIME` | the time that the bus is free before a START, and each step of a START or STOP, | take half a period |
| `UNKNOWN-BUS` | a bus on which no START was seen since TWEN became 1 | is free if both wires are high |
| `NO-ROW` | a master that is told to go on without a row for it | goes on with the next byte |
| `LOST-CLOCK` | a master that has lost | makes no more clock |
| `CALL-READ` | a general call for reading | is for nobody |
| `CALL-FIRST` | a general call that is also the own address | is a general call |
| `ENABLE-TIME` | TWEA | counts as it is when the ninth bit begins, and for a slave that sends when it ends |
| `RELEASE` | a slave | lets SCL go in the cycle in which TWINT is cleared |
| `DATA-TIME` | SDA | changes in the cycle in which SCL is seen low |
| `ERROR-OTHERS` | a chip that takes no part in a transfer | sees no error in it |
| `ERROR-LEAVE` | an error | is over when TWINT is cleared, also without TWSTO |
| `OFF-FLAG` | TWINT | is 0 while TWEN is 0 |

## State and scope

The model holds the registers, the levels of the wires in the last cycle, and the byte on its way
([`state.sexp`](state.sexp)). It gets the levels of both wires in each cycle.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 54 rules: 40 the data sheet states, 14 that a board has to answer |
| `contract-obligations.sexp` | the same 54 as promises, each with a positive and a negative check in `crates/semulith-board/src/atmega328p_twi/checks.rs` |
| `expectations/` | 31 steps in 4 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
