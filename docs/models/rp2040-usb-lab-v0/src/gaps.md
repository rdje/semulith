# What the materials do not contain

## What the data sheet leaves open

38 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Four matter most to a program.

**Data of the wrong kind without a buffer.** The kinds take turns, so that a device notices data that comes twice. Both sources look at the kind
before they look for a buffer. A device that is not ready would then acknowledge new data and lose it, because after each buffer its word has the kind
of the data before. In the model such data is put off.

**A buffer that is handed over in one write.** The data sheet warns that the controller may take the old length. The model takes the new one and
counts the write, so that a board can tell.

**An endpoint that refuses without a buffer.** By the data sheet it might only put the host off. In the model it refuses, as the standard has it.

**A longer packet than the buffer.** All of it is stored, over whatever stands behind.

## What the model does not have

- **The controller as a host.** A program that wants one is counted, and nothing happens.
- **The two wires.** A packet is whole or damaged. Its bits are not there one by one, and a program cannot drive the wires by hand.
- **The errors of older chips.** Those of revision B2 have `RP2040-E15` still: a certain damage in the place of an acknowledgement stops the
  controller for good. The model goes on.
