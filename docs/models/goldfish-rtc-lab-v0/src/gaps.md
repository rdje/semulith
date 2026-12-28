# What the materials do not contain

## A specification

Nobody wrote one for the clock as it is today. The authors of the Android emulator described an older form with five registers and an alarm that never
rings. QEMU's code has eight registers and an alarm that does. So the unit follows the code, at one commit, and another version of QEMU may differ.

## What the code leaves open

6 of the 29 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the clock answers
each with exactly one decision.

**The date.** QEMU takes it from the computer on which it runs, so no two runs see the same time. Here a board states the date at which it is
switched on, and a run can be repeated to the last bit.

**How soon an alarm rings.** In QEMU that depends on how busy the computer is. Here it is the first moment at which the time has reached the alarm.

**An access of another size.** The code says that the block takes 4 bytes, and what a program sees of anything else is up to the machine. The model refuses it.

## What the model does not have

- **The other order of bytes.** QEMU can build the block for processors that want it. A RISC-V machine does not.
- **A calendar.** The clock counts nanoseconds. Years, leap seconds and time zones are the program's.
