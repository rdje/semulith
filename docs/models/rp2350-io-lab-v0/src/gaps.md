# What the materials do not contain

## What the data sheet leaves open

10 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three matter most to a program.

**A number that names no function.** The table leaves cells empty. In the model such a pin belongs to nobody.

**An input without a pin.** A serial port that no pin belongs to sees a low level here, which it takes for a signal. A program should choose
the pins before it switches the device on.

**A short pulse.** The model notes every change that it is told, however soon the next one comes.

## What the model does not have

- **The non-secure side.** Every pin is on the secure side here, as after a reset. The block that hands pins over (`ACCESSCTRL`) has no model yet, and
  the data sheet does not say how the interrupts are split then.
- **The pads.** Pull-ups, the strength of a pin, the switch of its input and its latch are another block.
- **Time.** A signal needs a moment on its way, and two more cycles until a program sees it.
- **The debug port at the pins 0 to 3**, which the tables of the controls name for the number 0 and nothing explains.
