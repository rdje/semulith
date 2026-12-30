# What the materials do not contain

## What the product specification leaves open

47 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Four matter to a program.

**After the last byte.** The master does not stop by itself. In the model SCL stays 0 until a program starts STOP or the next transfer, and no other device can go on.

**After an error.** The model sends nothing more of a buffer after a byte that was refused. A program should start STOP.

**STOP while it is suspended.** Such a STOP is lost in the model. A program should start RESUME first.

**A buffer of no bytes.** Then only the address is sent, and LASTTX does not happen. A program that looks for a device this way should start STOP itself, and not
by a shortcut.

## What the model does not have

- **The other devices at the same address.** Older two-wire and serial interfaces share the registers. Each would be a unit of its own.
- **The pins.** The model says at which pins its lines are. The chip joins them.
- **Slow edges.** On a real bus a resistor pulls a line up, and that takes time. In the model a line is 1 as soon as everybody lets it go.
