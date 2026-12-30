# What the materials do not contain

## What the data sheet leaves open

10 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Two matter most to a program.

**The result of a real chip.** The data sheet has an error of two steps for a typical chip with a slow clock, and more with a fast one. The model has none, so
the same voltage always gives the same number. A program that reads twice and compares needs a test on a real board.

**The first result after a change of the reference.** The data sheet says that it may be wrong. In the model it is right.

## What the model does not have

- **The voltages.** The board gives them, also that of the sensor for the temperature.
- **A source with a high resistance.** The capacitor in the chip needs time to follow it (§24.6.1). The model takes the voltage as it is.
- **Two references at once.** If a voltage is at AREF and a program chooses another one, a real chip can be harmed.
- **The comparator.** `atmega328p-comparator-lab-v0` gets the pin that is lent to it.
