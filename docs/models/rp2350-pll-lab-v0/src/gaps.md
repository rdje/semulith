# What the materials do not contain

## What the data sheet leaves open

14 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three matter to a program.

**When it has locked.** A program should wait for the lock. In the model the lock is there at once, so a program that forgets to wait does not
notice.

**Settings outside of the limits.** The data sheet states limits and not what happens beyond them, and it states the lowest frequency of the oscillator
twice: 750 MHz in the section and 400 above the register. The model takes 750. A PLL outside of the limits never locks there, so the program waits for
ever and the mistake shows. A real chip may well run, a little outside of its limits.

**What a lost lock is.** One sentence says that an interrupt comes when a PLL loses its lock. Whether the flag is set already before the first lock,
the data sheet does not say, and advises to clear it once the lock is seen. A program that does so is right in both cases.

## What the model does not have

- **Jitter, and the time in which the frequency changes.** The output has one frequency before a write and another one after it.
- **A lock that is lost by itself.** It is lost if the crystal stops, or by a setting. Noise and heat are not modelled.
- **The limits of what is behind it.** The system can take 150 MHz and USB 48. A PLL does not know who uses its clock.
