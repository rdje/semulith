# What the materials do not contain

## What the data sheet leaves open

9 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Two matter most to a program.

**A length of 0.** After a power-up `CYCLES` is 0. In the model a group that is started so makes no ticks, and `RUNNING` stays 0.

**A new length for a group that runs.** The data sheet says that a program has to stop the group first. The model begins a new interval at the write.

## What the model does not have

- **The timers.** The block says when a tick comes, and not what is counted.
- **The reference clock.** The model is told of each cycle.
- **Which reset reaches the block.** The data sheet gives the values after one, and does not say which of the chip's resets below a power-up is meant.
