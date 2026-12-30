# What the materials do not contain

## What the data sheet leaves open

14 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Two matter most to a program.

**A supply that goes in the middle.** The data sheet says that a write needs a minimum voltage, and not what the byte is if there was less. In the model
the byte is `0xFF` then. A real chip could have any value there, so a program should keep a sum of what it has written, or two copies.

**The two halves.** A program can erase a byte at one time and write it at another one, which is faster at the moment that counts. The data sheet has the
time for each half only as "1.8ms", and does not say what happens to a byte that is written without being erased.

## What the model does not have

- **The wear.** A byte lasts for at least 100,000 writes, says §8.4. In the model it lasts for ever.
- **A supply that is too low while the chip runs.** The brown-out detector of `atmega328p-reset-lab-v0` is there to prevent it.
- **The programmer outside the chip.** It writes whole pages, by other ways (chapter 28).
- **An oscillator that is wrong.** §9.12.1 warns that a write can fail if the calibration makes it faster than 8.8 MHz.
