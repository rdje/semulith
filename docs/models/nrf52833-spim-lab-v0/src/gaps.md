# What the materials do not contain

## What the product specification leaves open

41 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three may matter to a program.

**Without CSN.** Three of the four masters do not select the other device. The program does that with a pin of its own, before START and after END.

**A stop.** The model makes END too, as the product specification suggests, and then STOPPED. A shortcut from END to START begins nothing then.

**The lines at rest.** In the model MOSI is 0 between two transactions. A real master may leave its last bit there.

## What the model does not have

- **A memory that is too slow.** In the model the bytes are always there in time.
- **Rates above 8 Mbps in the whole chip.** The model has them, but the chip moves its pins once in a cycle of 16 MHz. There 16 and 32 Mbps take as long as 8 Mbps.
- **Electrical times** below a cycle of 64 MHz, as those of the edges.
- **The known faults of the chip.** Nordic lists some in a document of its own, the errata. The model works as the product specification says.
