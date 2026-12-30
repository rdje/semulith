# What the materials do not contain

## What the data sheet leaves open

13 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Two matter most to a program.

**The byte that a slave sends when it has none.** The figure in the data sheet has the two shift registers as a ring, so in the model a slave sends back what
it received last. A real chip does the same as far as the figure tells, but the text does not say it.

**A clock that is too fast.** A slave needs each level of the clock for more than two cycles of its own. The model takes every edge that it sees, and does
not make the mistakes that a real chip can make then.

## What the model does not have

- **Which pins are outputs.** The port says what it does with a pin, and `atmega328p-port-lab-v0` has the direction. A program must set it.
- **The programmer outside the chip.** It uses the same pins while the chip is in its reset (§28.8).
- **The SPI mode of the serial port.** `atmega328p-usart-lab-v0` has it.
- **Being switched off.** The bit for that is one of `atmega328p-clock-lab-v0`.
