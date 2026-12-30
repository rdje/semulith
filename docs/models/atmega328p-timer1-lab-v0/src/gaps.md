# What the materials do not contain

## What the data sheet leaves open

10 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three matter most to a program.

**A counter above TOP.** A program that writes the counter, or lowers TOP, can leave the counter above it. In the modes 4, 12 and 14 it then goes on to 65535
and round, as the data sheet says. For the others the data sheet says nothing, and the model does the same there.

**A change of the edge.** A program that measures a pulse waits for its rising edge and then for its falling one. The data sheet tells it to clear the flag
after the change, so the change may capture by itself in the real chip. In the model it does not.

**A capture in the moment of a count.** The model takes the count before it. The difference is one.

## What the model does not have

- **The prescaler and T1.** They are a unit of their own, `atmega328p-prescaler-lab-v0`. The timer is told when it counts.
- **Which pins are used.** Table 14-3 has ICP1, OC1A and OC1B at the pins 0, 1 and 2 of port B, and the chip as a whole connects them.
- **The analog comparator as the input.** It has the bit that chooses. The timer is told how its input stands.
- **Switching the timer off to save power.** The bit is in a register of the chip.
