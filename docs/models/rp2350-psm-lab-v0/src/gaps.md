# What the materials do not contain

## What the data sheet leaves open

9 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three matter most to a program.

**A part that is forced into reset.** A program holds the second processor in reset with `FRCE_OFF` and lets it go. The data sheet speaks of a sequence
that runs after the write, so the bit might not be needed for longer. In the model the part stays in reset until the bit is cleared; a program that
forces the bus, or its own processor, does not come back.

**The registers after the watchdog.** Which parts a reset by the watchdog reaches is written in `WDSEL`. Whether that register holds its value
afterwards is not said. In the model it does.

**A ring oscillator that is stopped.** Many programs stop it when the crystal runs. In the model its part stays done; else the chip would go into
reset.

## What the model does not have

- **What a reset does to each part.** The chip as a whole does it.
- **The reset of the chip.** It comes from the supply, the pin `RUN`, the watchdog or a debugger, in a block of its own.
