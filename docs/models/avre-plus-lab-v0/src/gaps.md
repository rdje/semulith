# What the materials do not contain

## Open, and decided here

The manuals leave 12 things open. The unit has an answer to each, and `profile.sexp` gives its reason. A reading from a real chip could prove an
answer wrong.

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

## Known to differ from the chip

- **Reading ahead.** The real processor reads an instruction while the one before it runs. The model reads it when it runs. Only a program that changes
  the very next instruction could tell, and the chip stops the processor while it writes there (`D-FETCH`).
- **The cycle of an access.** The data sheet draws it for a load and a store. A call and an interrupt write two bytes, and the model puts both into the
  last cycle (`D-ACCESS-TIME`).

## Not this unit's

- **The memories, the devices, the clock and the reset.** They belong to the chip. So does what SPM does, and which interrupt is the most urgent one.
- **A debugger.** A breakpoint does nothing, as in a chip to which no debugger is attached.
- **The other versions of the core.** The instructions EICALL, EIJMP and ELPM for larger memories are not there, nor those of the XMEGA, nor the reduced
  core with 16 registers.
