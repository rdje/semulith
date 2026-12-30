# What the materials do not contain

## What the product specification leaves open

14 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Two matter to a program.

**No register for requests at all.** If a program disables all eight, the model never reloads the counter, so the chip is reset for certain.

**A request before the start.** The model forgets it. A program that asks first and starts then has to ask again.

## What the model does not have

- **The reset itself.** The model says when it comes. What it does to the chip, and which memory survives it, is a matter of the chip (§5.3).
- **The slow clock.** On the chip a running watchdog keeps an oscillator on. The model says that it needs the clock, and the clock device has to listen.
