# What the materials do not contain

## What the data sheet leaves open

24 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three matter most to a program.

**Which line gives way.** The data sheet says that two lines share a place, and not which of them a third one replaces. The model takes the one
whose last use is longer ago. How often a real program finds its line depends on it, so the counters of a chip may differ.

**The two words of a line.** One valid bit stands for both, so a line is read as a whole. Whether a processor gets its word as soon as it is there,
or only with the other one, is open. In the model it waits for both.

**The cache while it is off.** A program that writes the flash memory flushes the cache afterwards, as the boot ROM does. What a line is worth without
that is open. In the model it is still valid.

## What the model does not have

- **The interface of the flash memory.** The unit `rp2040-ssi-lab-v0` is that.
- **Damage to a memory.** The data sheet warns of writes during a flush. In the model they succeed, and are counted.
