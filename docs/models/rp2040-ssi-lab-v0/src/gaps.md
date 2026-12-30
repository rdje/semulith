# What the materials do not contain

## What the data sheet leaves open

33 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three matter most to a program.

**A write while the block is on.** The data sheet tells a program to turn the block off before it writes the controls. It does not say what happens
otherwise. In the model such a write has no effect and is counted, so that a board can tell.

**A read of the window over one line.** One section says that this works only with two or four lines. Two others describe it with one, as the simplest way
to start any memory. The model does it.

**The fourth transfer mode over four lines.** The section on such transfers knows only writing and reading, and the
register takes all four modes. In the model the fourth reads as the third does, and the first writes as the second does.

## What the model does not have

- **The cache.** Most reads of the window never come here.
- **Two other protocols, eight lines, and data on both edges of the clock.** A transfer in another protocol does not begin, and is counted.
- **The delay of the receiver.** The model's wires have no length.
