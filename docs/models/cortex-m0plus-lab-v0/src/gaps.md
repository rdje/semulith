# What the materials do not contain

## Open, and decided here

The manuals leave 17 things open. The unit has an answer to each, and `profile.sexp` gives its reason. A reading from a real chip could prove an
answer wrong.

| Record | What is open | What the model does |
| --- | --- | --- |
| `D-CONFIG` | which options the processor has | those of the RP2040 |
| `D-STACK-ALIGNED` | a stack pointer that is no multiple of 4 | the lowest two bits are dropped |
| `D-RESET-UNKNOWN` | the registers after a reset | zero, and LR all ones |
| `D-ENDIAN` | the order of the bytes | the lowest one first |
| `D-STM-BASE` | what STM stores for its base within the list | the old value |
| `D-UNPREDICTABLE` | an instruction that is UNPREDICTABLE | a HardFault, as for an undefined one |
| `D-BREAKPOINT` | BKPT without a debugger | a HardFault |
| `D-ENTRY-KEEPS` | R0 to R3, R12 and the flags in a handler | they keep their values |
| `D-TAIL-CHAIN` | a second exception at a return | it begins at once, without a new frame |
| `D-NO-LATE-ARRIVAL` | a more urgent interrupt while an exception begins | it begins afterwards. **The chip differs** |
| `D-WHOLE-INSTRUCTIONS` | an interrupt within LDM, STM, PUSH or POP | it waits for the end. **The chip differs** |
| `D-RETURN-VALUE` | a return value that means nothing | a HardFault, with the value in LR |
| `D-WORDS-ONLY` | a byte at the processor's registers | a HardFault |
| `D-CYCLES` | the cycles of an instruction | those of the processor's manual |
| `D-ENTRY-TIME` | the time until a handler runs | 15 cycles, or 7 |
| `D-RETURN-TIME` | the time of a return | the instruction and 8 cycles |
| `D-FETCH` | when an instruction is read | when it runs |

## Known to differ from the chip

- **A more urgent interrupt that comes while another one begins.** The real processor turns to the more urgent one and saves a frame. The model begins both,
  one right after the other. The order in which the handlers do their work is the same, and the stack is deeper for a moment (`D-NO-LATE-ARRIVAL`).
- **An interrupt during a list of registers.** The real processor gives up the instruction and does it again later. Here the interrupt waits for its end
  (`D-WHOLE-INSTRUCTIONS`). A program sees it in the time that an interrupt waits, and at a device that notices a second read.
- **The time of a return.** Neither manual gives it (`D-RETURN-TIME`).
- **Time in general.** The cycles are those of the manual for a memory that never waits. In the chip the flash memory does make the processor wait, and the
  model of the chip adds that.

## Not this unit's

- **The memories, the devices and the second processor.** They belong to the chip.
- **A debugger.** Its registers are not there, and an instruction for it is a fault, as in a chip to which no debugger is attached.
- **The other options of a Cortex-M0+.** The engine knows a processor without protected regions, without the timer or with a slow multiplication. The unit
  promises only the one of the RP2040.
