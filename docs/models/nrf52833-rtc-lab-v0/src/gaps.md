# What the materials do not contain

## What the product specification leaves open

12 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three matter most to a program.

**A value that is only one ahead.** The product specification guarantees the event for a value that is two ahead of the counter, and says that a
value one ahead may come too late. In the model it always comes too late, so a program that relies on it fails here at once, and not once a week.

**The old value.** When a register is written, the model still compares the next step with the old value. A program can get one event more than it
expects, as the product specification warns.

**The first step after a start.** The text and a drawing do not agree about it. The model makes the event.

## What the model does not have

- **The slow clock.** Where its edges come from is a matter of the clock device. Without them the counter stands, and tasks wait.
- **The time of a read.** A read of COUNTER takes five cycles of 16 MHz on the chip. The model of the counter answers at once; a chip can add the time.
- **Power.** The chip switches parts off for events that nobody needs. The model counts no current.
