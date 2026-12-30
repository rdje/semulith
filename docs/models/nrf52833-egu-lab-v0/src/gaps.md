# What the materials do not contain

## What the product specification leaves open

7 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. One matters to a program.

**The end of an interrupt.** After a program has cleared an event, the request may stay for up to four cycles. A program that ends its
interrupt earlier is then interrupted again without an event. The model ends the request at once, so it does not show this mistake.

## What the model does not have

- **The interconnect.** The model says which events have happened. Nothing here brings them to other devices.
- **The second device at the same address.** SWI is a name for a block whose interrupt a program sets in the processor itself.
