# What the materials do not contain

## What the data sheet leaves open

31 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three matter most to a program.

**A character without room.** A program that writes to a full queue without looking at `TXFF` loses something. The model drops the new character and
counts it, so that a board can tell.

**The transmit interrupt without the queues.** A character that finds the port free goes past the single room. The data sheet says that the
interrupt comes when a character *leaves* that room. Taken by the word, the first character would never interrupt, and a driver that waits for it
would hang. In the model it does interrupt.

**A burst exactly at the level.** The text about the DMA controller says that a burst is asked for *above* the level, and its own table and
example only work *at* the level. The model follows the table.

## What the model does not have

- **Infrared light and the modem signals.** The chip does not support them. Their bits hold what is written.
- **Arm's test registers** from `0x080`. The manual tells programs not to use them.
- **The answer of the DMA controller.** The model says what it asks for, as long as it does. How a transfer ends the request is the chip's to say.
