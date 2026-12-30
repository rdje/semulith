# What the materials do not contain

## What the product specification leaves open

14 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Two matter to a program.

**The correction.** Seventeen registers describe a curve of six straight parts. The product specification does not say how a result is computed
with them. The model keeps what is written there, and its results do not change.

**The error.** A real chip may be wrong by 5 °C. The model gives the temperature that the board has told it.

## What the model does not have

- **The heat of the chip.** The model does not compute how warm a chip becomes by its work. The board says it.
- **The clock.** The accuracy of the chip needs the crystal oscillator (§5.4). The model measures without it, too.
