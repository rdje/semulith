# What the materials do not contain

## What the data sheet leaves open

19 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three matter most to a program.

**Which line gives way.** The data sheet says that chance decides. The model has a sequence of its own, the same in each run, so the counters of a chip
differ from those of the model.

**Maintenance while the cache is off.** The data sheet does not say whether it works then. In the model it does, but not while the cache is powered down.

**An address behind both memories.** Without a pinned line there is nothing. The data sheet says only that the space is reserved. In the model an
access there is a bus error.

## What the model does not have

- **The interface to the memories.** The unit `rp2350-qmi-lab-v0` is that.
- **What a side is.** On a processor of Arm it is the secure state, and on the Hazard3 the machine mode. The chip as a whole says it with each access.
