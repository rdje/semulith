# What the materials do not contain

## Absent by design

- **No device tree.** A program has to know the board. The addresses are in `DOSSIER.md`.
- **No firmware services.** A program starts in machine mode, with nothing below it.
- **No watchdog.** A program that hangs hangs until the budget of the run is spent.
- **No disk and no network card.** The [third board](../../computer-lab-v0/src/introduction.md) has them, and no clock of the day.
- **No time zone, no leap second and no battery.** The clock counts nanoseconds, and forgets a date that a program has set when the run ends.
- **No atomic operation on a device, and no instruction fetch from one.** Both are access faults.

## Not yet there

- **Firmware probes.** The second and the third board have programs that use each device as a driver would, with every answer written down before the first run.
  The programs that judge this board are in its tests.
- **A gate's report and a release decision.** Both need the probes.
- **A system.** No operating system has run here yet.

## What the board never owed

Its own specification, an encoding space, and a reference model. Its addresses come from QEMU's `virt` machine, but it is not a copy of that machine, which has many
more devices and starts in a boot memory.
