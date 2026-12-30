# What the materials do not contain

## What the data sheet leaves open

7 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Two matter most to a program.

**Voltages that are nearly equal.** A real chip can be wrong by some millivolts, and noise makes the output go back and forth. The model has no error, so a
program that works here needs a test with two levels on a real board.

**The first value.** If AIN0 has the higher voltage when the chip starts, the output becomes 1. The data sheet does not say whether that sets the flag. In
the model it does not.

## What the model does not have

- **The pins of the converter.** `atmega328p-converter-lab-v0` says which of them takes the place of AIN1.
- **The reference after a sleep.** It needs 40 to 70 microseconds (Table 29-11). The board gives the voltage, and can let it come slowly.
- **The current into the pins.** The voltages are what the board says.
