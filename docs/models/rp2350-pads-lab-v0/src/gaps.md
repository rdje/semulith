# What the materials do not contain

## What the data sheet leaves open

8 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Four matter most to a program.

**A wire that floats.** A pad without a pull that nothing drives has a level by chance. The model has a low one, and tells it, so that the rules of
a board can refuse such a wire.

**Two parts at one wire.** If the chip and an outside part drive a pad to different levels, the model takes that of the outside part, and tells
it. On a real board this may do harm.

**An input that is off.** The chip sees a low level there.

**Settings that come together with `ISO`.** A program should set the pad first and isolate it with another write. In the model the latch shuts first, so
settings in the same write do not reach the pad.

## What the model does not have

- **The revision A2.** Its pins have a fault that the data sheet calls RP2350-E9: with the input on, a current from inside holds a pad at about 2.2 V, and
  the pull-down is too weak against it. A button to the supply then stays pressed. The model is that of A3 and A4, which do not have it. A program
  for a board with the revision A2 needs a resistor of 8.2 kΩ or less to ground.
- **A core without power.** The latches also shut when the chip switches the core off. The power manager has no model yet.
- **Voltages and currents.** A level is low or high. How strong and how fast a pad is, the model tells, but nothing depends on it.
- **The debug port** behind the pads SWCLK and SWD.
- **The converter** that measures the voltage at some of the pads.
