# What the materials do not contain

## What the data sheet leaves open

24 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three matter most to a program.

**How long a switch takes.** A program has to wait until `SELECTED` shows its choice. In the model the switch takes two cycles of the reference
clock, and `SELECTED` reads 0 until then, so a program that does not wait goes on with the old clock.

**A glitch.** A source must not be changed while the clock runs from it, because the logic behind it may be corrupted. The model does no harm, but
counts how often it happened, so that a run can say so.

**A divisor of 0.** The register tables say that it divides by 65,536, and the maker's library counts with 16,777,216. The model follows the tables.

## What the model does not have

- **The two cycles in which a clock stops.** A program should wait for them before it chooses another source. The model stops a clock at once, so a
  missing pause is not noticed.
- **Phase, duty cycle and jitter.** `NUDGE`, `PHASE` and `DC50` can be written and change nothing that the model shows.
- **The limits of what is behind a clock.** The system can take 133 MHz. The generators do not know it.
