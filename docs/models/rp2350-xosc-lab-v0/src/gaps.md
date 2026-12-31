# What the materials do not contain

## What the data sheet leaves open

14 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. One matters to nearly every program.

**What the switch reads.** The oscillator is started by a code of 12 bits. The maker's own library first writes 0 to this field, which is no code, and
then sets the bits of the right one. The data sheet says that a wrong code leaves the oscillator as it was, and not what the field reads then. If it
still held the code before, the library could not start the oscillator. So in the model the field holds what was written.

## What the model does not have

- **A frequency.** The model counts swings. Whoever composes the chip says how long one takes. A crystal that does not fit the range that was
  chosen swings all the same.
- **The way to the counter.** The data sheet says that a write to `COUNT` reaches it two cycles of the registers' clock later. In the model it is there
  at once.
- **A crystal that does not start.** If it is driven, it swings.
- **A clock at the crystal's pin.** The data sheet allows one of up to 50 MHz, with the oscillator switched off. A board that has one would have to
  say so.
