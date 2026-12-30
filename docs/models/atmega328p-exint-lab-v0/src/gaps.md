# What the materials do not contain

## What the data sheet leaves open

6 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Two matter most to a program.

**Waking up with an edge.** The chapter about these interrupts says that an edge on INT0 or INT1 is noticed without a clock, so it can wake the
chip from a deep sleep. The chapter about sleep says three times that only a low level can. The model follows the first, which is the block's
own chapter. A program that has to work on every chip uses the low level, or the change of a pin.

**Clearing a flag while something moves.** An edge that comes in the very cycle in which a program clears the flag is not lost in the model.
On a chip it may be.

## What the model does not have

- **Which pin is which.** Tables 14-3, 14-6 and 14-9 say it, and the chip as a whole connects them.
- **Outputs.** A pin that the program itself drives interrupts as well. The block is only told how the pins stand.
- **The time between two edges of the clock.** A pulse that is over before the clock samples it was never there.
