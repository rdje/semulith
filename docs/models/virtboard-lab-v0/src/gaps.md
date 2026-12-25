# What the materials do not contain

## Absent by design

- **No interrupt controller.** The timer block reaches the hart directly. The serial port's interrupt pin is unconnected and declared so, and
  drivers poll. The processor's two external levels stay low.
- **No atomic operation on a device.** The processor's contract gives atomic reads to main memory alone. The FU540's manual allows them at the timer
  block, so a program written for that chip can use one there; here it traps.
- **No storage and no network.** A program brings its data with it, as Linux does with an initial RAM disk.
- **One reset, a cold one.** A program that asks for a reset ends the run, and whoever runs it starts it again.
- **No boot ROM.** A program starts at its image's entry with every register 0. A boot loader that expects a device tree has to be given one
  by the image.

## Not yet there

- **A release decision.** The gate's report, `generated/profiles/virtboard-lab-v0/BOARD-REPORT.md`, asks five questions. Three are answered: the devices
  keep their rules, the composition holds, and the probes pass. Two are open: the processor's version 3 waits for its decision, and nobody has
  decided to release the board.
- **A trace or a snapshot of a run.** The runner has both for the processor alone.
- **archogen's own program.** The board was made for its first machine. Its test program has not run here yet: it does not set the serial port's
  format, which a real 16550 needs, and its next version will.

## What the board never owed

Its own specification, an encoding space, and a reference model. And it does not claim to be QEMU's machine: no run was compared with QEMU.
