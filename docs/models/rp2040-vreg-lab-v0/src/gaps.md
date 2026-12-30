# What the materials do not contain

## What the data sheet leaves open

10 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Two matter most to somebody who builds a board.

**How long the delays are.** The data sheet gives a typical and a greatest length for each. The model takes the typical one.

**Two causes at once.** A board may hold `RUN` low while its supply comes up. Which of the two the chip then names is not said. In the model it is
the supply.

## What the model does not have

- **The voltage itself.** How fast it follows the regulator depends on the capacitors and the load.
- **The monitor of the input.** It matters when a supply goes and comes back quickly.
- **The debug port.** The model only has the line by which it holds the chip in reset.
