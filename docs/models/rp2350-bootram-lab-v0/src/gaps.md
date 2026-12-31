# What the materials do not contain

## What the data sheet leaves open

8 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Two matter to a program.

**A narrow write to the memory.** The data sheet says that most registers of the chip take every write as one of 32 bits. The memory is reached the same
way, and the data sheet does not say whether it does so too. In the model it changes only the bytes that a write names, as a stack needs it.

**The memory after a reset.** In the model it stays as it was. The program in the ROM clears most of it anyway.

## What the model does not have

- **Who may reach it.** The chip refuses the side that is not secure, and a fetch of instructions.
- **The program in the ROM** and what it keeps there.
- **The time of an access.** A read of the memory takes three cycles, and a write four.
