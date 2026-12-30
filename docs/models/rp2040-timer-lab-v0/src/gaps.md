# What the materials do not contain

## What the data sheet leaves open

11 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three matter most to a program.

**An alarm for the present time.** The data sheet says that an alarm fires when the two times are equal. The model lets it fire at once. If a
chip waited for the next tick, it would fire 72 minutes later. The library of the maker sets an alarm and then looks whether its time has passed.

**Two reads of the lower half in a row.** The second one keeps the upper half anew. The data sheet warns of this case, because the processor that
read first may then get an upper half that does not fit.

**One bit without a name.** The maker's register description has a 1 in the reserved bit 0 of `DBGPAUSE` after a reset, and the data sheet has
no value there. Like every reserved bit, it reads 0 here.

## What the model does not have

- **The tick.** The watchdog block makes it of the reference clock, and a board connects the two.
- **The debugger.** The model is told when a processor is in debug mode, and nothing here puts it there.
