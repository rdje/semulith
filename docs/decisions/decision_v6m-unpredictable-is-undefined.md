# What the Armv6-M manual calls UNPREDICTABLE is treated as UNDEFINED

- **Type:** `decision`
- **Date:** `2026-12-30`
- **Status:** `active`
- **Owner / source:** `MCU-RP2040.1` slice a; Armv6-M Architecture Reference Manual (DDI 0419E), §A5.1.2

## The question

The manual gives some encodings and operands no meaning and calls them UNPREDICTABLE: a load of several registers with an empty list, `BX pc`, a bit
in a diagram that "should be" 0 and is 1. A real processor does something, and the manual does not say what. What does the model do?

## The decision

1. **Such an instruction is treated as an undefined one**: nothing changes and a HardFault begins. The manual allows it, because an unallocated
   instruction may do either.
2. **The model says which of the two it was.** Inside, the reasons are different (`Stop::Unpredictable`, `Stop::Undefined`), so a tool can tell a
   person that the program relies on something that Arm does not promise.
3. **The same holds for a byte or a halfword at the private bus** (0xE000_0000 to 0xE00F_FFFF), where the architecture has registers of a word.

## Why

A program that contains such an instruction has a mistake in it, and the model's user wants to know. A processor that guessed a result would hide the
mistake, and the guess would be wrong on the next chip. QEMU gives several of these encodings a result, as its Cortex-M3 does; the
comparison (`scripts/compare_armv6m.py`) counts them by name.

## Rejected

- **What the real Cortex-M0+ does.** Arm does not publish it, and this project has not measured it.
- **Stopping the run.** The program's own fault handler could then not be tested, and a fault that never happens on the chip would end a board's run.
