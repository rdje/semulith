# What the materials do not contain

## What the product specification leaves open

30 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three matter to a program.

**What HFCLKSTAT says without the crystal.** The model reads 0 there. A program that waits for the crystal should look at both of its bits, or at the event.

**The time of a calibration.** The model takes 16 ms. A program has to wait for the event.

**A reset with a watchdog that runs.** In the model its clock goes on. A real chip may let it wait for a moment.

## What the model does not have

- **Rates that are off.** Every oscillator of the model keeps exact time, so a calibration changes nothing.
- **The power that a clock needs.** The model does not count it, and does not turn the fast clock off while nothing asks for it.
- **The trace port.** TRACECONFIG keeps its value and does nothing.
