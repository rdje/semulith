# DOSSIER — `atmega328p-flash-lab-v0` (EXPERIMENTAL)

**The program memory** of Microchip's ATmega328P, the microcontroller of the Arduino UNO. Opened by `MCU-AVR.2` (`2026-12-30`,
[`docs/tasks/MCU-AVR.md`](../../docs/tasks/MCU-AVR.md)): how the
chip holds its program, and how a program writes a new one.

## The block

The address among the data. IN and OUT reach `SPMCSR` at `0x37`.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x057` | `spmcsr` | the command for the next SPM or LPM |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/atmega328p_flash.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/atmega328p_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `UNERASED` | a page that was not erased | has a 1 afterwards where both the old and the new word have one |
| `WORD-BITS` | Z6 to Z1 | do nothing when a page is written |
| `TIME` | to erase or to write | takes 4.5 milliseconds, the longest time of the table |
| `BUSY-STORE` | a store to SPMCSR in that time | changes only SPMIE |
| `BLOCKED-READ` | a blocked section | reads as ones |
| `LOCKED-READ` | LPM | reads ones where the lock bits do not allow it |
| `FUSES-OTHER` | the address of the fuses | is only Z1 and Z0, and bits without a name are 1 |
| `SIGNATURE-OTHER` | the other addresses of the signature | read as ones |
| `SIGNATURE-WITH` | SIGRD together with more than SPMEN | does nothing |
| `RESET-TIME` | a write | is complete at once when a reset comes |
| `POWER` | a page that was being changed when the supply went | is erased |

## State and scope

The model holds the memory, a buffer of a page, the fuses, and what is on its way
([`state.sexp`](state.sexp)). A write takes its time, and blocks the pages that it blocks on the chip.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 40 rules: 29 the data sheet states, 11 that a board has to answer |
| `contract-obligations.sexp` | the same 40 as promises, each with a positive and a negative check in `crates/semulith-board/src/atmega328p_flash/checks.rs` |
| `expectations/` | 16 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
