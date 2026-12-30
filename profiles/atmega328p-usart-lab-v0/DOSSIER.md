# DOSSIER — `atmega328p-usart-lab-v0` (EXPERIMENTAL)

**The serial port** of Microchip's ATmega328P, the microcontroller of the Arduino UNO. Opened by `MCU-AVR.2` (`2026-12-30`,
[`docs/tasks/MCU-AVR.md`](../../docs/tasks/MCU-AVR.md)): characters over
one line in each direction, and a master for an SPI bus.

## The block

Addresses among the data. IN, OUT, SBI and CBI reach none of them.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x0c0` | `ucsr0a` | the flags, the errors of the next character, the double rate, and the filter for addresses |
| `0x0c1` | `ucsr0b` | the interrupts that are enabled, receiver and transmitter, and the ninth bits |
| `0x0c2` | `ucsr0c` | the mode, parity, stop bits and size, or the order and the phase on an SPI bus |
| `0x0c4` | `ubrr0l` | the lower eight bits of the rate |
| `0x0c5` | `ubrr0h` | its upper four bits |
| `0x0c6` | `udr0` | read: the next character that was received; written: the next one to send |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/atmega328p_usart.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/atmega328p_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `PHASE` | when the start bit begins | with the next clock of a counter that runs all the time, so within the time of a bit |
| `LOAD` | when a character leaves the buffer of an idle transmitter | at once, so `UDRE0` stays 1 |
| `SET-AND-CLEAR` | `TXC0` when a frame ends as it is cleared | is set |
| `OFF-WRITE` | a character for a transmitter that is off | waits until it is on |
| `FIRST-LOW` | a line that is low when the receiver starts | is no start bit until it was high |
| `OVERRUN-WHEN` | the character with which `DOR0` comes | is the first one after those that were lost |
| `EMPTY-READ` | `UDR0`, `RXB80` and the errors without a character | read 0 |
| `CHANGE` | a frame during which something changes | keeps its format, and another rate counts at once; it is given up when the SPI mode begins or ends |
| `RESERVED` | the sizes 4 to 6, parity mode 1 and mode 2 | are 8 bits, no parity, and the asynchronous mode |
| `CLOCK-RUNS` | a common clock between frames | goes on |
| `SPI-RESERVED` | the bits without a use in the SPI mode | keep what is written |

## State and scope

The model holds six registers, the counter of the rate, a frame in each direction, a character that waits to be sent, and up to three that were
not read ([`state.sexp`](state.sexp)).

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 48 rules: 37 the data sheet states, 11 that a board has to answer |
| `contract-obligations.sexp` | the same 48 as promises, each with a positive and a negative check in `crates/semulith-board/src/atmega328p_usart/checks.rs` |
| `expectations/` | 27 steps in 5 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
