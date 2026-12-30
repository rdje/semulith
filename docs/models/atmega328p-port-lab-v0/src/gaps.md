# What the materials do not contain

## What the data sheet leaves open

4 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Two matter most to a program.

**A pin that nothing holds.** It may read anything. In the model it reads 0, and `floating` names such pins, so that a board can warn.

**Two that drive against each other.** The chip and something outside may both drive a pin. In the model the chip's level is there, and
`fights` names the pins.

## What the model does not have

- **Which device decides for which pin.** Tables 14-4 to 14-11 say it, and the chip as a whole does it.
- **Voltages and currents.** A pin is high or low.
