# What the materials do not contain

## What the data sheet leaves open

30 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the part answers each
with exactly one decision. Three of them matter to programs.

**The high-pass filter, clicks and sleep.** The data sheet has their registers and does not say how they work. The model keeps what is written
there, lets every value through, never finds a click and never sleeps. A program that waits for a click waits for ever.

**The zero of the thermometer.** The data sheet says how much the value changes with a degree, and not where it begins. In the model 0 is
25 degrees.

**What ends the news.** Which read clears the bit for a new value is not said. In the model it is the read of the upper register of a direction.

## What the model does not have

- **Noise.** A real sensor shows other values each time, a few thousandths of g apart, and each one is a little wrong in its own way. The model
  shows exactly what it is told to feel.
- **Time to settle.** After a jump of the acceleration a real sensor needs a while until its values follow. The model follows at once.
- **The interface SPI.** The micro:bit does not use it.
