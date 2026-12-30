# What the materials do not contain

## What the data sheet leaves open

8 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three matter most to a program.

**A counter above TOP.** A program that writes the counter, or lowers TOP, can leave the counter above it. In mode 2 it then goes on to 255 and round,
as the data sheet says. For the modes with pulses the data sheet says nothing, and the model does the same there.

**A blocked match.** A write to the counter blocks the next match. Where the match is also the end of the round, the model goes on past it.

**The moment of the overflow in the modes with two slopes.** The flag comes at 0, and the model sets it when the counter leaves 0, as the next
chapter says for timer 1.

## What the model does not have

- **The prescaler and T0.** They are a unit of their own, `atmega328p-prescaler-lab-v0`. The timer is told when it counts.
- **Which pins are the outputs.** Table 14-9 has OC0A at pin 6 of port D and OC0B at pin 5, and the chip as a whole connects them.
- **Switching the timer off to save power.** The bit is in a register of the chip.
