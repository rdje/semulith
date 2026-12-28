# What the materials do not contain

## What the manual leaves open

13 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three of them matter most to a program.

**When a clock is ready.** The manual has a bit for each oscillator and one for the PLL, and a greatest time for the PLL only. In the model
they are ready at once, so a program that forgets to wait does not notice.

**What a wrong setting does.** The PLL has ranges that "must be observed". In the model a PLL outside of them never locks and gives no clock.
A program that waits for the lock waits for ever, which shows the mistake.

**How fast the ring is.** The trim that gives 72 MHz is measured for each chip. The board gives the model a frequency for each trim value.

## Where the manual disagrees with itself

- `pllr` has three bits in Table 11 and two in the text.
- `plloutdivby1` has six bits in Table 13 and is one bit in the text.
- Table 12 allows a ratio of 39 at 10 MHz. Only even ratios can be set.

## What the model does not have

- **Time.** The block gives a frequency. Whoever composes the chip decides what a frequency means for its steps.
- **Power.** Switching an oscillator off to save power has no effect but that it stands still.
- **`procmoncfg`.** The manual names it and says nothing else.
