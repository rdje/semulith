# What the materials do not contain

## What the data sheet leaves open

7 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Two of them matter most to a program.

**When a part is ready.** A program should wait for a bit in `RESET_DONE`. In the model the bit is there at once, so a program that forgets
to wait does not notice.

**After the watchdog.** The data sheet says that the watchdog resets the parts that were chosen. In the model they stay held afterwards, as
after a power-up. One sentence of the data sheet's overview can be read as if the watchdog let them go.

## What the model does not have

- **The parts.** The block says which part is held. What a held part does with an access is that part's business, and the chip's.
- **Time.** Letting a part go takes none.
