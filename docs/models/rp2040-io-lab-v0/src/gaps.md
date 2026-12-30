# What the materials do not contain

## What the data sheet leaves open

9 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three matter most to a program.

**A number that names no function.** The table leaves cells empty, and has no column for 0. In the model such a pin belongs to nobody.

**An input without a pin.** A serial port that no pin belongs to sees a low level here, which it takes for a signal. A program should choose
the pins before it switches the device on.

**A short pulse.** The model notes every change that it is told, however soon the next one comes.

## What the model does not have

- **The pads.** Pull-ups, the strength of a pin and the switch of its input are another block.
- **Time.** A signal needs a moment on its way, and two more cycles until a program sees it.
- **Fifteen functions** that only the maker's register description names: a debug port at four pins, and an outside part for USB at eleven.
