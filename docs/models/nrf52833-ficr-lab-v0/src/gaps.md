# What the materials do not contain

## What the product specification leaves open

6 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. One matters to a program.

**The correction of the temperature sensor.** The registers have the values, but the product specification does not say how they come to the
sensor. In the model a program has to copy them.

## What the model does not have

- **What a real chip has.** The values of the model are made up by the one who builds the chip. They are not those of any chip that was sold.
- **Registers without a meaning.** A real chip may have more words in this place. The model reads 0 there and counts it.
