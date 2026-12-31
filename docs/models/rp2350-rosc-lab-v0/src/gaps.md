# What the materials do not contain

## What the data sheet leaves open

23 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Four are worth knowing.

**How fast it is.** The data sheet says 11 MHz nominally, and from 4.6 to 19.6 MHz. A real chip has a rate of its own, which moves with voltage and
temperature. In the model the board states one number.

**The divider after a reset.** One section of the data sheet says 8, and so does what it tells about the program in the ROM. The table of the register
says 32. In the model it is 8.

**The random drives.** On a real chip the clock changes all the time, so that nobody can read secrets from the supply current. In the model a stage with
a random drive has the mean delay of its settings, so the clock is steady and about 15 percent faster than without.

**The random bits.** A model that took them from the computer could not repeat a run. So the bits are a fixed sequence, one step for each read.

## What the model does not have

- **Drift.** The frequency changes only when a program changes it.
- **The shift of the second output.** The model says whether that output is there and how fast it is.
- **The limit of the chip.** The data sheet says that the logic does not run at the highest range. The model would.
