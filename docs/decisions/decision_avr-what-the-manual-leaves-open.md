# What the AVR manual leaves open, and what the model does

- **Type:** `decision`
- **Date:** `2026-12-30`
- **Status:** `active`
- **Owner / source:** `MCU-AVR.1` slice a; AVR Instruction Set Manual (DS40002198B), data sheet of the ATmega328P (DS40002061A)

## The question

At some points the manual calls a result undefined, or says nothing. A model has to do something there. What?

## The decision

| Where | The documents | The model |
| --- | --- | --- |
| a word that is no instruction | nothing | the processor stands before it and says so (`Step::Reserved`). It does not guess, and no time is lost in a program that has gone wrong |
| a load or a store whose pointer moves and is the register itself, as `LD r26, X+` (§6.66 to §6.68, §6.72, §6.114 to §6.116) | "The result of these combinations is undefined" | the manual's steps in their order: a load writes the register before the pointer moves, and a store takes the register's value first. The processor counts how often a program does this |
| the 32 registers after a reset | nothing | 0 at the beginning; a later reset leaves them as they are |
| an interrupt after `SEI` or `RETI` (data sheet §7.7) | one more instruction is executed first | the same; `SEI` is `BSET 7` |
| an interrupt after a write to the status register that sets the bit I | nothing | no such delay |
| `BREAK` without a debugger (§6.13) | does nothing | the same; with one, the processor stops |
| the program counter at the end of the program memory | has as many bits as the memory needs | goes on at the beginning |
| cycles | table 5-3 and the tables of section 5, for memory inside the chip | those; an interrupt takes 4 cycles, and 4 more out of sleep (data sheet §7.7.1). `SPM`'s time is the chip's |

## Why

Where the manual calls a result undefined, a chip still does something, and it does the same each time. Nobody has published what. So the model does
the most plain thing and counts it, and a program that depends on it can be found.

## How to apply

If a measurement on a chip, or its maker, says more, the row changes and the count for it ends.
