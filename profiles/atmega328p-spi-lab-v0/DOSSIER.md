# DOSSIER — `atmega328p-spi-lab-v0` (EXPERIMENTAL)

**The SPI port** of Microchip's ATmega328P, the microcontroller of the Arduino UNO. Opened by `MCU-AVR.2` (`2026-12-30`,
[`docs/tasks/MCU-AVR.md`](../../docs/tasks/MCU-AVR.md)): how two chips
exchange a byte over three wires and a fourth one that chooses.

## The block

Addresses among the data. IN and OUT reach them at `0x2C` to `0x2E`.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x04c` | `spcr` | what the port is |
| `0x04d` | `spsr` | its flags, and double speed |
| `0x04e` | `spdr` | the byte to send, and the one received |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/atmega328p_spi.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/atmega328p_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `START` | the first edge of the clock | comes half a period after the store |
| `SLAVE-DELAY` | a slave | sees an edge in the cycle in which it comes |
| `SLAVE-IDLE` | a slave whose clock is not at rest | waits for the first edge that leaves the level of rest |
| `RING` | a slave without a new byte | sends the one that it received last |
| `IDLE-LEVEL` | a pin between two bytes | has the next bit with CPHA at 0, and the last one with CPHA at 1 |
| `END` | a byte | is complete with the last edge of the clock |
| `FLAG-LATER` | a flag that is set after SPSR was read | stays when SPDR is reached |
| `COLLISION-SLAVE` | a byte of a slave | is on its way since the first edge of SCK |
| `FAULT-OFF` | a low level at SS while SPE is 0 | does nothing |
| `GIVEN-UP` | a byte on its way | is lost when SPE or MSTR changes |
| `CHANGE` | a change of the other bits | has its effect at once |
| `STORE-OFF` | a byte that is written while SPE is 0 | waits in the shift register |
| `DATA-START` | SPDR | reads 0 after a reset |

## State and scope

The model holds the control register, the flags, two bytes, and how far the byte on its way is
([`state.sexp`](state.sexp)). It gets the levels of the four pins, and says what it does with each.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 35 rules: 22 the data sheet states, 13 that a board has to answer |
| `contract-obligations.sexp` | the same 35 as promises, each with a positive and a negative check in `crates/semulith-board/src/atmega328p_spi/checks.rs` |
| `expectations/` | 17 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
