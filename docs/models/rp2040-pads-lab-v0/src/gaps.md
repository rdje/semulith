# What the materials do not contain

## What the data sheet leaves open

7 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three matter most to a program.

**A wire that floats.** A pad without a pull that nothing drives has a level by chance. The model has a low one, and tells it, so that the rules of
a board can refuse such a wire.

**Two parts at one wire.** If the chip and an outside part drive a pad to different levels, the model takes that of the outside part, and tells
it. On a real board this may do harm.

**An input that is off.** The chip sees a low level there.

## What the model does not have

- **Voltages and currents.** A level is low or high. How strong and how fast a pad is, the model tells, but nothing depends on it.
- **The debug port** behind the pads SWCLK and SWD.
- **The converter** that measures the voltage at four of the pads.
