# What the materials do not contain

## What the data sheet leaves open

16 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Four matter most to a program.

**The encoder for a video signal.** The data sheet names another standard for what it gives. The model does not have it: its registers read 0, and the
model counts who asks for them.

**A lane that turns.** The tables of the interpolators say that the bits that leave below come back above, and the text calls it a shift. The model
follows the tables. A mask that leaves out the upper bits, as in every program of the data sheet, makes both the same.

**The side that is not secure.** It has no timer. The model gives it 0 there, and a chip may give a bus error.

**The flags of the mailboxes.** The text says that any write clears them, and the table that only a 1 does. The model follows the table.

## What the model does not have

- **Which device a pin is given to.** The pins of this block reach the outside only if the chip's switch for the pins has chosen it, and if the pad is
  not isolated.
- **The way from a pin to `GPIO_IN`.** It takes two cycles more, unless a program turns that off in another block. Whoever composes the chip
  gives the levels as they arrive.
- **Two accesses in one cycle.** The model takes one after the other. Whoever composes the chip has to ask for processor 0 first.
- **The view of the other side.** The secure side finds it `0x2_0000` further. The chip decides from the address which side an access means.
