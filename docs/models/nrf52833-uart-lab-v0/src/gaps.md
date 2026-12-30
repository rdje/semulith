# What the materials do not contain

## What the product specification leaves open

41 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Four matter to a program.

**A byte that comes too early.** The model loses a byte that is written before the last one has been sent, and counts it. A program should wait for TXDRDY.

**The order of clearing and reading.** The next byte is in RXD as soon as the last one has been read. A program that clears RXDRDY after the read, and not before
it, waits in vain.

**A queue that is full.** The new byte takes the place of the last one. In a real chip another byte may be lost.

**A stop.** STOPTX cuts off the byte that is on its way. A program should wait for TXDRDY before it.

## What the model does not have

- **The newer port.** The device UARTE at the same address takes its bytes from the memory. It is a unit of its own.
- **The pins.** The model says at which pins its signals are. The chip joins them.
- **Noise.** The receiver of a real chip may read each bit more than once. The model reads it once, in its middle.
