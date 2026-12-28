# What the materials do not contain

## What the manual leaves open

20 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three of them matter most to a program.

**Where the causes are.** `pmucause` tells why the chip woke and why it was reset. The manual lists the values and not the bits. The
model has the first in the bits 0 and 1 and the second in the bits 8 and 9. That is a choice of the laboratory. Programs that were
written for the real chip will show whether it is the right one (`MCU-FE310.5`).

**What survives a reset.** Most registers have an X where their reset value should be, and a sentence says that a reset "resets all state".
In the model they are 0 when power is applied, and any other reset leaves them.

**What happens at a bad moment.** A program can ask for sleep while the wakeup program still runs, or when the event that should wake it is
already there. The model keeps the request, and wakes at once.

## What surprises a program

- Each write to the watchdog or to the power unit needs a key of its own.
- A compare value that nobody has set is 0, and every count is at least 0: the interrupts of both counters are pending from the
  first cycle on.
- To read a count of 48 bits, a program reads the upper half, the lower half and the upper half again.

## What the model does not have

- **Fractions of a cycle.** A tick is a whole cycle of the slow clock.
- **Voltages.** The outputs that switch the supplies are told, and the board decides what follows.
