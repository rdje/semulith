# What the materials do not contain

## What the data sheet leaves open

10 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Two matter most to a program.

**When it has locked.** A program should wait for the lock. In the model the lock is there at once, so a program that forgets to wait does not
notice.

**Settings outside of the limits.** The data sheet states limits and not what happens beyond them. In the model such a PLL never locks, so the
program waits for ever and the mistake shows. A real chip may well run, a little outside of its limits.

## What the model does not have

- **Jitter, and the time in which the frequency changes.** The output has one frequency before a write and another one after it.
- **The limits of what is behind it.** The system can take 133 MHz and USB 48. A PLL does not know who uses its clock.
