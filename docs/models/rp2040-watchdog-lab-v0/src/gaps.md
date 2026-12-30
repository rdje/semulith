# What the materials do not contain

## What the data sheet leaves open

11 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Two matter most to a program.

**The block after its own reset.** The data sheet says that the watchdog itself is not reset when it resets the rest of the chip. Taken by the
word, it would still be enabled with a counter of 0, and would reset the chip again and again. It also says that the scratch registers persist,
which would need no words if everything did. In the model `CTRL` and `TICK` go back to their first values, and the reason and the scratch registers
stay.

**A tick of 0 cycles.** After a power-up the generator is enabled, and has 0 cycles for a tick. The model makes no tick then, because the chapter
about the timer says that a program has to start it.

## What the model does not have

- **What a reset reaches.** The registers `WDSEL` of the reset controller and of the power-on state machine choose it.
- **The program in the ROM** that looks into the scratch registers after a reset.
- **The debugger.** The model is told when a processor is in debug mode, or JTAG on the bus.
