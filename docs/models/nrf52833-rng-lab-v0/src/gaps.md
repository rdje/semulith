# What the materials do not contain

## What the product specification leaves open

13 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three matter to a program.

**Which numbers come.** The chip makes them from noise. The model has a sequence that begins at a seed, so that a run can be repeated.

**The time.** On the chip it varies from number to number. The model always takes the typical time, so a program that relies on it works here and
may fail on the chip.

**The bias.** Without the correction the numbers of the chip may lean to one side. Those of the model never do, so a program that has forgotten
the correction does not show it here.

## What the model does not have

- **Noise.** There is no source of true random numbers in the model.
