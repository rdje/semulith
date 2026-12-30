# What the materials do not contain

## Open, and decided here

The manuals leave 21 things open. The unit has an answer to each, and `profile.sexp` gives its reason. A reading from a real chip could prove an
answer wrong.

| Record | What is open | What the model does |
| --- | --- | --- |
| `D-CONFIG` | which options the processor has | those of the nRF52833 |
| `D-RESET-UNKNOWN` | the registers after a reset | zero, and LR all ones |
| `D-ENDIAN` | the order of the bytes | the lowest one first |
| `D-STM-BASE` | what STM stores for its base within the list | the old value |
| `D-EXCLUSIVE-SIZE` | how much memory LDREX marks | all of it |
| `D-UNPREDICTABLE` | an instruction that is UNPREDICTABLE | a UsageFault, as for an undefined one |
| `D-PRIORITY-BITS` | how many bits a priority has | three |
| `D-ENTRY-KEEPS` | R0 to R3, R12 and the flags in a handler | they keep their values |
| `D-TAIL-CHAIN` | a second exception at a return | it begins at once, without a new frame |
| `D-NO-LATE-ARRIVAL` | a more urgent interrupt while an exception begins | it begins afterwards. **The chip differs** |
| `D-WHOLE-INSTRUCTIONS` | an interrupt within a list or a division | it waits for the end. **The chip differs** |
| `D-PRECISE` | when a store reports that the bus refused it | at once. **The chip can be later** |
| `D-NO-TRACE` | the registers for tracing and debugging | not there. **The chip has them** |
| `D-FLOAT-KEEPS` | S0 to S15 after they have been stored | they keep their values |
| `D-CYCLES` | the cycles of an instruction | those of the processor's manual |
| `D-REFILL` | the time of a branch | one cycle more, the shortest |
| `D-DIVIDE-TIME` | the time of a division | 2 cycles and one for each three bits of the result, at most 12 |
| `D-ENTRY-TIME` | the time until a handler runs | 12 cycles, or 6 |
| `D-RETURN-TIME` | the time of a return | 10 cycles, or 27 |
| `D-SAVE-TIME` | the time to store waiting floating-point registers | 17 cycles |
| `D-FETCH` | when an instruction is read | when it runs |

## Known to differ from the chip

- **A more urgent interrupt that comes while another one begins.** The real processor turns to the more urgent one and saves a frame. The model begins both,
  one right after the other. The order in which the handlers do their work is the same, and the stack is deeper for a moment (`D-NO-LATE-ARRIVAL`).
- **An interrupt during a list of registers or a division.** The real processor breaks off the list and goes on with it later, and begins the division again.
  Here the interrupt waits for the end (`D-WHOLE-INSTRUCTIONS`). A program sees it in the time that an interrupt waits.
- **A store that the bus refuses.** The real processor can report it a few instructions later, and then does not know the address. Here the fault belongs
  to the store (`D-PRECISE`).
- **The registers for tracing.** The chip has them, with a counter of cycles that programs like to read. Here they read as 0 (`D-NO-TRACE`).
- **Time in general.** The cycles are those of the manual for a memory that never waits, with the shortest branch. Two loads one after the other can overlap
  in the real processor, and a result that the next instruction needs can cost a cycle. Neither is modelled.
- **Two errors of the real processor.** Revisions r0p0 and r0p1 can lose the result of a root or a quotient in a very short handler, and can be wrong in the
  last place of a fused product with a very small sum. The model does both right.

## Not this unit's

- **The memories and the devices.** They belong to the chip.
- **A debugger.** Its registers are not there, and an instruction for it is a fault, as in a chip to which no debugger is attached.
- **The other options of a Cortex-M4.** The engine knows a processor without the floating-point unit, with another number of interrupts, or with addresses
  for single bits. The unit promises only the one of the nRF52833.
