# What the materials do not contain

## What the manual leaves open

7 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. One of them is a disagreement.

**The second half of a centred cycle.** The text says that the deglitch circuit allows one fall there. In the figure the pending bit takes
the comparison itself, and nothing holds it. Both give the same waveform as long as nobody changes a compare value in that half. The
model follows the figure.

## What surprises a program

- A compare value of 0 is always reached, and the compare values have no value after a reset. So all four interrupts can be pending
  before a program has done anything.
- The period is one step longer than `pwmcmp0`.
- With a scale, the count goes to 0 when the scaled part has been all ones. The bits above it are never used, unless a program
  writes them.

## What the model does not have

- **Time.** The block counts cycles. Whoever composes the chip decides what a cycle is.
