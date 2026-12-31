# What the materials do not contain

## What the product specification leaves open

35 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three may matter to a program.

**A voltage outside the range.** The model gives the lowest or the highest result.

**The time of a conversion.** The product specification says that it is less than 2 microseconds after the time for listening. In the model it is 2.

**A sample at the wrong moment.** In the model a SAMPLE does nothing while a conversion goes on, before a START, and after the buffer is full.

## What the model does not have

- **Noise and errors.** A real converter has some, and the product specification has limits for them. The model gives what the formula says. So a calibration takes its time and changes nothing.
- **The source of a voltage.** How long a weak source needs to load the converter, and how far the resistors at an input move it, is not in the model.
- **The known faults of the chip.** Nordic lists some in a document of its own, the errata. The model works as the product specification says.
