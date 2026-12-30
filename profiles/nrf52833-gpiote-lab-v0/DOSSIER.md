# DOSSIER — `nrf52833-gpiote-lab-v0` (EXPERIMENTAL)

The **tasks and events of pins** (GPIOTE) of Nordic's nRF52833, the chip of the micro:bit V2. Opened by `MCU-NRF52833.2` (`2026-12-30`,
[`docs/tasks/MCU-NRF52833.md`](../../docs/tasks/MCU-NRF52833.md)): buttons
interrupt the program through it, and other devices can change a pin at an exact time.

## The block

There is one, at `0x4000_6000`.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` to `0x01c` | `out0…7` | does what POLARITY says to the pin |
| `0x030` to `0x04c` | `set0…7` | sets it high |
| `0x060` to `0x07c` | `clr0…7` | sets it low |
| `0x100` to `0x11c` | `in0…7` | an edge at the pin of channel n |
| `0x17c` | `port` | the signal DETECT of a port has risen |
| `0x304` | `intenset` | a 1 lets an event interrupt |
| `0x308` | `intenclr` | a 1 ends that |
| `0x510` to `0x52c` | `config0…7` | the mode, the pin, the polarity and the first level |

The expected reads in `expectations/` were derived from the product specification by hand, before a program ran. The model is `crates/semulith-board/src/nrf52833_gpiote.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/nrf52_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `TASK-OTHER` | a write of another value than 1 to a task | starts nothing |
| `TASK-READ` | a read of a task | 0 |
| `EVENT-OTHER` | a write of another value than 0 to an event | is ignored |
| `INTERRUPT-END` | the end of a request | with the store that clears its event or disables it |
| `ACCESS-OTHER` | a misaligned access, or not one of 32 bits | refused |
| `RESERVED` | an offset that the overview does not name | reads 0, ignores the write, and counts it |
| `RESERVED-BITS` | the reserved bits | read 0 and ignore writes |
| `EVENT-BUFFER` | the input buffer of a pin in the event mode | connected by the channel |
| `CONFIG-EDGE` | the first level after a write to `CONFIG` | no edge |
| `PORT-BOTH` | the signals DETECT of the two ports | each of them makes the event when it rises |
| `CONFIG-AGAIN` | a second write to `CONFIG` in the task mode | gives the level of `OUTINIT` again |
| `SAME-TIME` | tasks at the same time | those in one period of 16 MHz |
| `OTHER-MODE` | a task of a channel that is not in the task mode | does nothing |
| `MODE-OTHER` | the value 2 of `MODE` | no mode, like 0 |
| `SHARED` | two channels with one pin | the lower number decides |

## State and scope

The model holds the settings of eight channels, the level that each has given to its pin or seen there, and the events
([`state.sexp`](state.sexp)). It is told the levels of the pins, and says what a channel decides for its own.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 34 rules: 19 the product specification states, 15 that a board has to answer |
| `contract-obligations.sexp` | the same 34 as promises, each with a positive and a negative check in `crates/semulith-board/src/nrf52833_gpiote/checks.rs` |
| `expectations/` | 12 steps in 2 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
