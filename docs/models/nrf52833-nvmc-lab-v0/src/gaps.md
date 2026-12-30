# What the materials do not contain

## What the product specification leaves open

24 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three matter to a program.

**The times.** The model always takes the greatest time of the table. A real chip is often quicker, so a program has to look at READY.

**A store that is not enabled.** In the model it does nothing, and nothing tells the program.

**A page that was erased for a part of the time.** The model leaves its content as it was. A real chip may read anything there.

## What the model does not have

- **Wear.** A page of a real chip endures 10,000 erases for certain. The model does not count them.
- **The time that the cache saves.** The model says whether an instruction is in the cache. How long the processor waits for one that is not is a matter of the chip.
- **The meaning of the settings.** This unit stores them. What each one does stands in the section about UICR (§4.5).
