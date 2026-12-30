# What the materials do not contain

## What the data sheet leaves open

3 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. The first matters to a program that measures exactly.

**The first clock.** After the prescaler was set back, the data sheet does not say how many cycles pass until a timer counts. In the model it is a
whole period.

## What the model does not have

- **The prescaler of timer 2.** It is a part of that timer. Only the bit that sets it back is here.
- **Which pin is which.** Table 14-9 has T0 and T1 at pins 4 and 5 of port D, and the chip as a whole connects them.
