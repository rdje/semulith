# What the materials do not contain

## What the product specification leaves open

11 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three may matter to a program.

**An access that is only partly in a region.** A region can begin and end at any byte. In the model one byte in the region is enough for the event.

**An instruction.** In the model an instruction that comes from a watched part of the memory is a read of it.

**A region with its ends exchanged.** In the model it watches nothing, so a program with this mistake never gets an event.

## What the model does not have

- **The address.** Neither the unit nor the model keeps the address of an access. The program reads it from the instruction that was interrupted.
- **A debugger.** What a debugger reads and writes makes no event here.
