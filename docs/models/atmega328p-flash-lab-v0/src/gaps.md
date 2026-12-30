# What the materials do not contain

## What the data sheet leaves open

11 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Two matter most to a program.

**The time for a page.** A real chip needs between 3.7 and 4.5 milliseconds. The model always takes the longest time, so a program that waits for a fixed time and
not for the bit fails here if its time is too short.

**A read where nothing may be read.** The data sheet says that the program may end up in an unknown state. The model gives ones, and an instruction of ones is none
that the data sheet has.

## What the model does not have

- **Another tool.** The programming through the pins from outside is not modelled. A board gives the memory, the fuses and the lock bits.
- **The wear.** A real page can be written about 10,000 times.
- **A supply that is too low.** The model knows a supply that is there or not.
- **The table of the interrupts.** Where it is, and the register that moves it, belong to the chip.
