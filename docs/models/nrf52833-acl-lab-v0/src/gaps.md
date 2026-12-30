# What the materials do not contain

## What the product specification leaves open

11 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three may matter to a program.

**A size that is not one of whole pages.** In the model such a region protects nothing. A program that relies on it is found out by a test.

**A page of two regions.** In the model everything is forbidden that one of them forbids.

**An erase of the whole flash.** In the model it is forbidden as long as one page is protected.

## What the model does not have

- **Instructions in the cache.** Whether an instruction of a region without permission can still come from the cache is not specified. The chip that composes the unit decides it.
- **An erase that goes on.** The lists are asked when an erase begins. A region that begins to count later does not stop it.
