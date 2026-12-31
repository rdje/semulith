# What the materials do not contain

## What the data sheet leaves open

13 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Four matter most to a program.

**An alarm for the present time.** The data sheet says that an alarm fires when the two times are equal. The model lets it fire at once. If a
chip waited for the next tick, it would fire 72 minutes later. The library of the maker sets an alarm and then looks whether its time has passed.

**What the lock covers.** The data sheet has one sentence about it. In the model it holds for every register, so an alarm that fires in a locked timer
interrupts for ever. A program that locks a timer should not use its alarms.

**Two reads of the lower half in a row.** The second one keeps the upper half anew. The data sheet warns of this case, because the processor that
read first may then get an upper half that does not fit.

**One bit without a name.** The maker's register description has a 1 in the reserved bit 0 of `DBGPAUSE` after a reset, and the data sheet has
no value there. Like every reserved bit, it reads 0 here.

## What the model does not have

- **The ticks.** The block of the tick generators makes them of the reference clock, and a board connects the two.
- **The debugger.** The model is told when a processor is in debug mode, and nothing here puts it there.
- **Who may use which timer.** The chip can give one of the two to programs that are not secure. That is decided in another block.
