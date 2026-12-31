# What the materials do not contain

## What the data sheet leaves open

9 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Two matter most to a program.

**The block after its own reset.** The data sheet says that only a reset of the whole chip resets the watchdog. Taken by the word, it would still be
enabled with a counter of 0 after a smaller one, and would ask for a reset again and again. It also says that the scratch registers persist, which would
need no words if everything did. In the model `CTRL` goes back to its first value, and the reason and the scratch registers stay.

**The reason after a reset of the whole chip.** The data sheet says that `REASON` logs the last reset, and that a reset of the whole chip resets the
watchdog even if the watchdog has asked for it. In the model the reason is lost then. The power manager notes it elsewhere.

## What the model does not have

- **What a reset reaches.** The registers `WDSEL` of the power manager, the power-on state machine and the reset controller choose it.
- **The ticks.** The block of the tick generators makes them.
- **The program in the ROM** that looks into the scratch registers after a reset.
- **The debugger.** The model is told when a processor is in debug mode or is reset by a debugger, or when JTAG is on the bus.
