# What the materials do not contain

## What the data sheet leaves open

15 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three matter most to a program.

**How many pieces wait.** The data sheet does not say how deep the two queues are. The model takes four pieces in each. A program that looks at the flags
is right in any case. One that sends five or more without a look may lose some.

**The time of an access.** The data sheet says how long each part of a transfer is on the lines. It does not say how long the bus waits beside that. In
the model it does not, so a program that runs from the memory without the cache is a little faster than on the chip.

**A transfer that waits when the direct mode begins.** The select pin of the memory may still be low, because the next access could go on. In the model
the direct mode ends that at once.

## What the model does not have

- **The cache.** Most reads of a window never come here. It also says whether a window may be written.
- **The times of the pins.** When a bit is taken, and how long the select pin is low before the first clock, do nothing here: the model's wires have no length.
