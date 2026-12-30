# What Armv7-M leaves to a processor, and what the model does

- **Type:** `decision`
- **Date:** `2026-12-30`
- **Status:** `active`
- **Owner / source:** `ARM-ALL.2` slices a and c; Armv7-M Architecture Reference Manual (DDI 0403E.e), Cortex-M4 Technical Reference Manual (100166_0001, r0p1)

## The question

At many points the manual says UNPREDICTABLE, UNKNOWN, IMPLEMENTATION DEFINED, or nothing. In two places it contradicts itself. What does the model do there?

## The decision

1. **What is UNPREDICTABLE is treated as UNDEFINED**, as on Armv6-M ([the decision there](decision_v6m-unpredictable-is-undefined.md)): nothing changes and a
   UsageFault begins. The manual allows it. The model counts these instructions apart from the undefined ones, so that a tool can report them.
2. **Where the processor's manual has an answer, the model takes it**, and the architecture's options are values of `Options`.
3. **Elsewhere the model does what the table says.**

| Where | The manuals | The model |
| --- | --- | --- |
| R0 to R12, the flags and the process stack pointer after a reset (§B1.5.5) | UNKNOWN | zero |
| R0 to R3, R12 and the flags at the beginning of an exception (§B1.5.6) | UNKNOWN | they keep their values |
| `MSR FAULTMASK` with a 0 in a HardFault or an NMI | the pseudocode of the instruction (§B5.2.3) leaves the mask as it is; the text (§B1.4.3) and `CPSIE f` (§B5.2.1) speak of setting it only | the mask is cleared. The manual of Armv8-M has the zero in its pseudocode |
| the frame of an NMI cannot be written (§B1.5.11) | by the text the fault begins first only if it is more urgent; the pseudocode (`DerivedLateArrival`) lets a HardFault begin first in any case | the NMI begins, and the HardFault waits. The manual of Armv8-M has it so in its pseudocode too (§E2.1.103) |
| a load to the PC from an address that is not a multiple of 4 | UNPREDICTABLE | a UsageFault, UNALIGNED |
| `STREX` after an `LDREX` of another address (§A3.4.1) | the size of the marked memory is IMPLEMENTATION DEFINED; in the Cortex-M4 it is the whole memory (§3.6) | the same: the store happens |
| a bus fault of a store that waits in the write buffer | the Cortex-M4 can report it later, as IMPRECISERR | there is no write buffer: each bus fault is precise |
| an interrupt during `LDM`, `STM` or a division | the Cortex-M4 breaks these off (§3.9.2) | **not modelled**: an instruction is one step, and the interrupt begins after it |
| a frame whose status word speaks of an `LDM` that was broken off | the instruction goes on at the register named there | the instruction begins from its first register |
| a late arrival (§B1.5.11) | IMPLEMENTATION DEFINED; the Cortex-M4 has it | **not modelled**: a beginning is one step of 12 cycles, and what is more urgent begins right after it, with a frame of its own |
| `LDM` or `POP` of which one access fails (§B1.5.10) | the base register keeps its value; of the others the manual says nothing | no register changes |
| an access across the border of two regions of memory (§3.4.3) | UNPREDICTABLE; the Cortex-M4 does something else at each border | each part is an access of its own |
| an access to the addresses of single bits with a byte or a halfword (§3.7) | the manual speaks of words | the lowest bit of what is stored counts, and a load gives 0 or 1 |
| a region number that the protection unit does not have (§B3.5) | UNPREDICTABLE | the number less the number of regions |
| a region whose base does not fit its size | UNPREDICTABLE | the lower bits of the base are ignored |
| the time of a division | 2 to 12 cycles (table 3-1); how many is not said | 2, and one more for each three bits of the quotient, at most 12 |
| the time of a refill after a branch | 1 to 3 cycles, depending on the target | 1; a chip can choose another value in `Options` |
| two loads that overlap, and an `IT` that takes no time | they save a cycle (§3.3.3) | not modelled: each instruction takes the cycles of the table |
| the registers for tracing and debugging (DWT, ITM, FPB) | optional | not there: they read as zero, and a write changes nothing |

## The floating-point unit

| Where | The manuals | The model |
| --- | --- | --- |
| S0 to S31 and FPSCR after a reset | UNKNOWN | zero |
| S0 to S15 and FPSCR after an exception has saved them (§B1.5.6, §B1.6.3) | UNKNOWN | they keep their values |
| CPACR with two different fields for the unit, or with the reserved value | UNPREDICTABLE | as every UNPREDICTABLE instruction: a UsageFault, counted apart |
| FPCCR, written by a program so that other faults could begin but a HardFault could not (`TakePreserveFPException`) | UNPREDICTABLE | the same |
| the first words of a frame cannot be written, and registers of the unit wait | the pseudocode notes their place all the same | the same |
| the time of an instruction that first saves waiting registers | not said | a cycle for each of the 17 words, and then its own |
| an exception while waiting registers are saved | the Cortex-M4 breaks the saving off and begins again (§7.2.7) | **not modelled**: it begins after the instruction |
| a result that the next instruction uses | a cycle more (§7.2.3) | not modelled |
| `VDIV` and `VSQRT` before instructions for whole numbers | one cycle, as they go on side by side (§7.2.3) | not modelled: always 14 |
| erratum 776924: a very short program of an interrupt can lose the result of `VDIV` or `VSQRT` | revisions r0p0 and r0p1 have it | the result is there |
| erratum 839676: a fused product with a sum that is very small can be wrong in its last place | revisions r0p0 and r0p1 have it | the result is right |

## Two manuals of the same processor

The manual of the first revision (DDI 0439B, r0p0) gives `MLA` and `MLS` two cycles and a return from an exception twelve. Its own errata sheet of 2010 corrects the
multiplications to one cycle, and the later manual (100166_0001, r0p1) has one and ten. The model follows the later one. It is also the revision that chips have.

## Why

Each answer is one that the architecture allows a processor to give, so a program that works here for a good reason works there. Two runs of the same program
are the same. A program sees the three rows in bold and the time only if it measures cycles or reads a register that changes with every access.

## How to apply

The Cortex-M3 and the Cortex-M7 get their own values of `Options` from their own manuals. A row of this table that differs there becomes an option. The registers for
tracing come with the first program that needs them; the cycle counter of the DWT is the likeliest.
