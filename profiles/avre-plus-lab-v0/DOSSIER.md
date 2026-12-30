# `avre-plus-lab-v0`: Microchip's AVR of 8 bits

The processor of the ATmega328P, the chip of the Arduino UNO (`MCU-AVR.1`, 2026-12-29). It has 32 registers of 8 bits, one memory for the program
and another one for the data, and runs 111 named instructions in 86 encodings, nearly all of them 16 bits long.

## Status

Experimental. No gate has judged the unit, and no decision releases it.

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 47 rules: 34 that the manuals state, 12 where they leave something open, and one about the comparison |
| `contract-obligations.sexp` | the same 47 as promises, and 8 things that the processor expects of its surroundings; each with a positive and a negative check in `crates/semulith-avr/src/guests/checks.rs` |
| `guests/` | 373 steps of 21 programs. The record of each was worked out by hand from the manuals |
| `interactions.sexp` | five concerns, and which guest holds each pair of them |
| `references.sexp` | QEMU, with which random programs are compared |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pins, the state, the decisions, the release identity |

The engine is `crates/semulith-avr`, and its instructions are rows of `definitions/avr/avre-plus.sexp`.

## What the manuals leave open

| Record | What is open | What the model does |
| --- | --- | --- |
| `D-CONFIG` | which of the seven cores, and which sizes | those of the ATmega328P |
| `D-POINTER-LOADS-ITSELF` | a moving pointer that is loaded or stored through itself, as `LD r26, X+` | the manual's steps in their order, and a count |
| `D-RETURN-ADDRESS` | the order of the two bytes of a return address | the lower byte at the higher address |
| `D-END-OF-PROGRAM` | what comes behind the last word of the program memory | the first one |
| `D-WRITING-PROGRAMS` | what SPM does, and its time | what the surroundings say |
| `D-RESET-REGISTERS` | the 32 registers at the beginning | 0, and a later reset leaves them |
| `D-AFTER-A-STORE` | an interrupt after a store that sets I | it begins at once |
| `D-SLEEP-MASKED` | an interrupt that asks a sleeping processor while I is 0 | it sleeps on, unless its owner wakes it |
| `D-BREAKPOINT` | BREAK without a debugger | nothing |
| `D-NO-INSTRUCTION` | a word that is no instruction | the processor stands before it and says so |
| `D-ACCESS-TIME` | the cycle in which an instruction reaches the data | the last one |
| `D-FETCH` | when an instruction is read | when it runs |

## The guests

| Guest | What it does | Steps |
| --- | --- | --- |
| `asleep` | the sleep, an interrupt that ends it, one that cannot, the watchdog, a breakpoint | 17 |
| `bits` | one bit of a register whose other bits must not notice | 6 |
| `branches` | every branch, with its flag alone and with all the others | 112 |
| `differences` | differences, comparisons and NEG, with every flag | 19 |
| `flags` | each flag alone, by its name and by its number | 19 |
| `inside` | the registers, the stack pointer and the flags as bytes of the data | 14 |
| `interrupts` | two interrupts at once, one within another, and what comes between them | 30 |
| `jumps` | jumps forwards, backwards and to an address in Z | 7 |
| `logic` | operations on bits, and which flags stay | 14 |
| `memory` | loads and stores with each pointer, moving and at a distance | 31 |
| `moves` | moves, exchanged halves, one bit through T | 12 |
| `nothing` | a word that is no instruction | 3 |
| `own` | a pointer that is loaded or stored through itself | 7 |
| `products` | products of numbers and of fractions, with and without a sign | 14 |
| `rewrite` | a program that writes an instruction and runs it | 9 |
| `shifts` | shifts by one place, and the bit that falls out | 12 |
| `skips` | instructions that leave out the next one, of one word or two | 12 |
| `stack` | calls and returns, and the two bytes of an address | 15 |
| `sums` | sums of one byte and of two, with every flag | 11 |
| `tables` | bytes from the program memory | 6 |
| `wrap` | from the end of the program memory to its beginning | 3 |

## Checking it

```sh
cargo test -p semulith-avr guests             # the records, step by step
python3 scripts/compare_avr.py                # random programs beside QEMU
```
