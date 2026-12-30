# What the materials do not contain

## What the data sheet leaves open

19 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Two are worth knowing.

**How fast it is.** The data sheet says 6.5 MHz nominally, and from 1.8 to 12 MHz. A real chip has a rate of its own, which moves with voltage and
temperature. In the model the board states one number.

**The random bits.** A model that took them from the computer could not repeat a run. So the bits are a fixed sequence, one step for each read.
They look random to a program, and no two of its numbers are alike, but the next run gets the same ones.

## What the model does not have

- **Drift.** The frequency changes only when a program changes it.
- **The shift of the second output.** The model says whether that output is there and how fast it is.
- **The limit of the chip.** The data sheet says that the logic does not run at the highest range. The model would.
