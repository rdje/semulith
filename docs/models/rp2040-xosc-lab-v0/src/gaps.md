# What the materials do not contain

## What the data sheet leaves open

14 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. One matters to nearly every program.

**What the switch reads.** An oscillator of this chip is started by a code of 12 bits, and the data sheet says that a wrong code starts it too. The
maker's own library first writes 0 to this field, which is a wrong code, and then sets the bits of the right one. In the model the oscillator
starts at the first of the two, the flag for a bad write is set, and the field holds what was written.

## What the model does not have

- **A frequency.** The model counts swings. Whoever composes the chip says how long one takes.
- **A crystal that does not start.** If it is driven, it swings.
- **A clock at the crystal's pin.** The data sheet allows one of up to 50 MHz, with the oscillator switched off. A board that has one would have to
  say so.
