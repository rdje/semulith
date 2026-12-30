# What the materials do not contain

## What the data sheet leaves open

15 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three matter most to a program.

**A division by 0.** The data sheet does not say what it gives. The model gives the largest quotient and leaves the dividend.

**A result that is read too early.** A division takes eight cycles. A program that does not wait gets the results of the division before, so
its mistake shows.

**The flags of the mailboxes.** The text says that any write clears them, and the table that only a 1 does. The model follows the table.

## What the model does not have

- **Which device a pin is given to.** The pins of this block reach the outside only if the chip's switch for the pins has chosen it.
- **The way from a pin to `GPIO_IN`.** It takes two cycles more, unless a program turns that off in another block. Whoever composes the chip
  gives the levels as they arrive.
- **Two accesses in one cycle.** The model takes one after the other. Whoever composes the chip has to ask for processor 0 first.
