# What Armv6-M leaves to a processor, and what the model does

- **Type:** `decision`
- **Date:** `2026-12-30`
- **Status:** `active`
- **Owner / source:** `MCU-RP2040.1` slice a; Armv6-M Architecture Reference Manual (DDI 0419E), Cortex-M0+ Technical Reference Manual (DDI 0484C)

## The question

At several points the manual says UNKNOWN, IMPLEMENTATION DEFINED, or nothing. A model has to do something there. What, and is it one possible processor?

## The decision

| Where | The manual | The model |
| --- | --- | --- |
| registers at the reset (§B1.5.5) | R0 to R12, LR, the flags and the process stack pointer are UNKNOWN | zero; LR is all ones, which no program can return to |
| registers at the beginning of an exception (§B1.5.6) | R0 to R3, R12 and the flags are UNKNOWN | they keep their values |
| `STM` with its base in the list, not as the lowest (§A6.7.58) | the word stored for the base is UNKNOWN | the base's old value |
| a write to the lowest two bits of a stack pointer (§A5.1.3) | UNPREDICTABLE; they read as zero | they are dropped |
| bit 0 of the address in a frame, at the return (§A3.2.1) | an address that is not even is UNPREDICTABLE | the bit is ignored |
| tail-chaining (§B1.5.12) | allowed; the Cortex-M0+ has it | done: the frame stays where it is, and the next exception begins at once |
| a late arrival (§B1.5.11) | IMPLEMENTATION DEFINED; the Cortex-M0+ has it | **none**: a beginning is one step of 15 cycles. What arrives in it and is more urgent begins right after it, with a frame of its own |
| an interrupt during `LDM`, `STM`, `PUSH`, `POP` or a slow multiplication (§B1.5.10) | IMPLEMENTATION DEFINED; the Cortex-M0+ abandons the instruction and repeats it | **none**: an instruction is one step, and the interrupt begins after it |
| a load of several registers of which one access fails (§B1.5.10) | the base register keeps its value; nothing on the others | no register changes. QEMU keeps those that were loaded before |
| a frame that cannot be written (§B1.5.11) | the HardFault becomes pending, and the more urgent exception is taken | the same; out of a HardFault the processor locks up at the priority of the exception that began, as the Cortex-M0+ does for the NMI |
| a frame that cannot be read (§B1.5.8, §B1.5.12) | for the status word: a HardFault with the process stack, lockup at the HardFault's priority with the main stack; for the others, one of the two | the status word's rule for all eight words |
| a return value that is reserved, or does not fit the active exceptions (§B1.5.8) | UNPREDICTABLE | a HardFault begins in place of the return, with the value in LR |
| a frame whose exception number does not fit the return (§B1.5.8) | UNPREDICTABLE | the frame is restored and pushed again, and the HardFault begins with the return value in LR, as Armv7-M defines it |
| the cycles until an exception begins | at most 15 on the Cortex-M0+ with memory that never waits | 15, of which 8 write the frame; 7 if it stays where it is |
| the cycles of a return, and of an instruction that ends in a fault | nothing | those of the instruction, and 8 to read the frame |

The two rows in bold are where the Cortex-M0+ does something else. A program sees the difference only in the time at which an interrupt begins, in
the depth of its stack, and in an access that the real processor makes twice. The manual tells programs not to use these instructions where a second
access would matter.

An instruction that ends with a fault has changed no register, so it can be run again (§B1.5.9, §B1.5.10).

## Why

Each answer is one that the architecture allows a processor to give, so a program that works here for a good reason works there. Where the manual says UNKNOWN, a fixed
value makes two runs the same. A program that reads one of these registers before it has written it would get another value on a chip; a tool that
warns of this can be built on the model, and is not part of it.

## How to apply

Another chip with this architecture takes the same answers. If its maker documents a different one, it becomes a value of `Options`.

Late arrival and the abandoned instructions come with the first program or device for which they matter: a measurement of the time of interrupts, or a
register that reacts to being read.
