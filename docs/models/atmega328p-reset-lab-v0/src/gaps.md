# What the materials do not contain

## What the data sheet leaves open

10 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Two matter most to a program.

**The flags after the supply has come.** On a real board the pin RESET is often low for a moment while the supply comes. The data sheet does not say whether
`EXTRF` is 1 then. In the model it is, so a program should not take `PORF` alone for a proof.

**The clock of the watchdog.** It has "128kHz" by name, and other tables show that it changes with the supply and the temperature. The model gets each
cycle from outside, and a board says how fast they come.

## What the model does not have

- **How long the chip needs to start.** It is a rule of `atmega328p-clock-lab-v0`, because the fuses for the clock choose it.
- **Where the first instruction is.** The fuse `BOOTRST` can move it into the boot section. The chip as a whole decides that.
- **The voltage at the pin RESET.** The board says whether the pin is low or high. What is between is not modelled.
- **The reference voltage of 1.1 V.** The comparator and the converter use it.
