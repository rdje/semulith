# What the materials do not contain

## What the data sheet leaves open

11 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Two matter most to a program.

**The registers after the watchdog.** Which parts a reset by the watchdog reaches is written in `WDSEL`. Whether that register holds its value
afterwards is not said. In the model it does.

**A ring oscillator that is stopped.** Many programs stop it when the crystal runs. By the word of the section its part is done once it was stable,
and nothing is said of later. In the model it stays done; else the chip would go into reset.

## What the model does not have

- **What a reset does to each part.** The chip as a whole does it.
- **The reset of the chip.** It comes from the supply, the pin `RUN` or the debugger, in a block of its own.
