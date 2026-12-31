# What the materials do not contain

## What the data sheet leaves open

10 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Two matter most to a program.

**The revision.** Programs read it to know which errors of the chip they have to work around. The data sheet does not print its value. The model has
the one of the register description, revision 3.

**On what a program runs.** The overview says that `PLATFORM` reads 1. By the table a 1 would mean a chip that is still in an FPGA. In the model it
reads 1. The other register of that name, in `TBMAN`, says plainly that this is a chip.

## What the model does not have

- **What the switches do elsewhere.** The block holds them, and the chip acts on them. The data sheet warns that an access to a memory that is powered
  down can spoil what it holds.
