# What the materials do not contain

## What the product specification leaves open

19 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three matter to a program.

**A USB cable that is there at the start.** The model makes no event for it. A program has to look at bit 0 of USBREGSTATUS once.

**The levels.** A real chip warns up to 5 % earlier or later. The model takes the nominal voltage, and the typical one where there is no other.

**The old register for the memory.** After a reset RAMSTATUS reads 0xf in the model, because all sections are on. Its table has 0.

## What the model does not have

- **Current.** The model does not count how much the chip needs. The converter, the latency and the memory change nothing that it measures.
- **The time to wake up.** The product specification has typical times for it (§5.3.8.3). They are a matter of the chip as a whole.
- **What stands in the memory after a reset.** The model says which sections keep their content. What a reset by the watchdog or by the pin does to it is not known.
