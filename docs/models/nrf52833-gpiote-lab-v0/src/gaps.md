# What the materials do not contain

## What the product specification leaves open

15 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three may matter to a program.

**The input buffer.** Every pin starts with its buffer disconnected. The product specification does not say whether a channel in the event mode
connects it. In the model it does, so a program that forgets the buffer still gets its events here.

**The first level.** A write to CONFIG is no edge in the model, whatever level the pin has.

**Two channels with one pin.** The product specification warns of it. In the model the channel with the lower number decides, so the mistake can stay
unnoticed.

## What the model does not have

- **Very short pulses.** The model sees the levels that it is shown. How long a pulse has to be on the real chip is not in this chapter.
- **Power.** An event of one channel needs a clock on the real chip, and the event of a whole port does not. The model counts no current.
