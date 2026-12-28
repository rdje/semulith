# What the materials do not contain

## Absent by design

- **No device tree.** A program has to know the board, and `a1` is 0. The start and the addresses are in `DOSSIER.md`.
- **No firmware services.** The boot program sets the processor's state and jumps. It answers no call.
- **No watchdog.** A program that hangs hangs until the budget of the run is spent.
- **No disk, no network and no clock of the day.** The [third board](../../computer-lab-v0/src/introduction.md) has the first two.
- **No atomic operation on a device, and no instruction fetch from one.** Both are access faults.

## Not yet there

- **Firmware probes.** The second and the third board have programs that use each device as a driver would, with every answer written down before the first run.
  The programs that judge this board are in its tests.
- **A gate's report and a release decision.** Both need the probes.
- **A system.** No operating system has run here yet. archogen's code generator, which writes a system for a described machine, is to be the first.

## What the board never owed

Its own specification, an encoding space, and a reference model. It is not a copy of anything, so there is nothing to compare it with but its own dossier.
