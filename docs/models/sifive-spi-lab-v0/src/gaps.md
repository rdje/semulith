# What the materials do not contain

## What the manual leaves open

20 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. The ones that matter most:

**How many frames a queue holds.** The chapter never says. The same chip's UART has queues of eight, and the marks here have three bits. The
model takes the number as a parameter, so that a wrong guess can be corrected in one place.

**The order of an address.** The chapter says how many bytes of address go to the flash, and not which first. The model sends the highest
first, as the read command 0x03 of the flash memories that the manual names expects it.

**A queue at its mark.** By one sentence an interrupt falls when the queue reaches the mark, by the next one when it has passed it. The model
follows the first.

## What surprises a program

- After a reset the first block shows the flash. Frames that a program queues wait until it writes 0 to `fctrl`.
- A new divisor, format or mode takes effect only when the frame under way is over.
- An answer that nobody fetches is lost once the queue is full. A program that only sends has to set `dir`, or fetch the answers.

## What the model does not have

- **Single bits.** It exchanges whole frames. So the delays for sampling (`extradel`, `sampledel`) are kept and have no effect.
- **The time of a read of the window.** It takes none. A program that runs from the flash is faster here than on the chip.
- **Writes to the window.** The manual calls it read-only and execute-only. The composing board refuses them.
