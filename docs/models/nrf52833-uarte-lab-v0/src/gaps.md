# What the materials do not contain

## What the product specification leaves open

35 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Four matter to a program.

**The queue.** The model has room for six bytes, like the older port at the same address. A real chip may have less for a program that is late with its next buffer.

**A second start.** STARTTX does nothing in the model while a buffer is being sent. A program should wait for ENDTX.

**A port that is turned off too early.** The model stops at once, and nothing tells the program what is lost.

**A buffer outside the data RAM.** The model sends zeros and loses what arrives. A real chip may stop with a hard fault, for example for a text in the flash.

## What the model does not have

- **The older port.** The device UART at the first address has other registers for its data. It is a unit of its own.
- **The pins.** The model says at which pins its signals are. The chip joins them.
- **Noise.** The receiver of a real chip may read each bit more than once. The model reads it once, in its middle.
