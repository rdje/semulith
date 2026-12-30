# What the materials do not contain

## What the data sheet leaves open

12 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Two matter most to a program.

**The calibration.** A program can write `OSCCAL` to make the oscillator inside faster or slower. The data sheet promises no numbers for it, only a figure of
what one chip did. In the model the oscillator keeps its 8 MHz. The Arduino UNO does not use this oscillator.

**How long waking up takes.** The data sheet has numbers for the four deep ways to sleep, and none for idle and for noise reduction. The model takes them to need
none, because the source of the clock never stopped.

## What the model does not have

- **What a program reads from a module that is shut.** The data sheet only says that it cannot read the registers. The chip as a whole decides that.
- **The resets and the watchdog.** They are a block of their own, which takes the time for the start from here.
- **The pins.** With a crystal, two pins of port B belong to it, and with `CKOUT` a third one gives the clock. The chip as a whole connects them.
- **How much current the chip takes.** The model knows time and no current.
- **The debugger of the chip.** While its fuse is programmed some clocks run on in every sleep.
