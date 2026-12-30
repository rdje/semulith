# What the materials do not contain

## What the product specification leaves open

13 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Two matter most to a program.

**The first step.** After a start the first step of the counter may be shorter than the others. The product specification only says that the
timer is as accurate as one step. The model takes a whole step.

**Changes while the timer runs.** The product specification warns of them. The model takes a new prescaler or a new width at once, so it does
not show this mistake.

## What the model does not have

- **The clock.** The model is told of each cycle of 16 MHz. Where they come from, and how exact they are, is a matter of the clock device.
- **Power.** The chip saves some when a timer needs no more than 1 MHz. The model does not count it.
