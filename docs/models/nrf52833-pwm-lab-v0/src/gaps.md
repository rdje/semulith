# What the materials do not contain

## What the product specification leaves open

23 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three may matter to a program.

**A start.** In the model the first period begins with the cycle after SEQSTART. A real unit reads the memory first.

**Very short periods.** A real unit repeats a value if the next one is not there in time. In the model the memory is always fast enough.

**A start or a stop in the middle of a period.** Both wait for its end. The last one of them counts, but a start after a stop begins anew.

## What the model does not have

- **The load at a pin.** What a loudspeaker or a light makes of the pulses is a matter of the board.
- **The known faults of the chip.** Nordic lists some in a document of its own, the errata. The model works as the product specification says.
