# What the materials do not contain

## What the data sheet leaves open

9 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. One matters most to a program.

**The order of the turns.** Masters of the same priority have a port in turn. Who begins is not said, so two processors that start together may meet
in another order than on the chip. A program may not rely on either.

## What the model does not have

- **How long an access takes.** That depends on what is behind the port, and the chip knows it.
- **Which port an address belongs to.** The map of the addresses is part of the chip.
