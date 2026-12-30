# What the materials do not contain

## What the product specification leaves open

7 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Two matter most to a program.

**An input buffer that is disconnected.** Every pin starts that way after a reset. The product specification says that the level is then not
valid. The model reads 0, so a program that forgets to connect the buffer never sees a high level.

**The pins that P1 does not have.** Their bits read 0 in the model.

## What the model does not have

- **Strength.** The high drive differs from the standard drive by the current alone. The model does not count currents.
- **Time.** A real pin takes some nanoseconds to rise or fall. In the model it does so at once.
- **Analogue levels.** A wire is high or low. The devices that measure a voltage get it from the board.
