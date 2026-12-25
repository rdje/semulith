# What the materials do not contain

## Absent by design

- **No interrupt controller.** The timer block reaches the hart directly. The serial port's interrupt pin is unconnected and declared so, and
  drivers poll. The processor's two external levels stay low.
- **No storage and no network.** A program brings its data with it, as Linux does with an initial RAM disk.
- **One reset, a cold one.** A program that asks for a reset ends the run, and whoever runs it starts it again.
- **No boot ROM.** A program starts at its image's entry with every register 0. A boot loader that expects a device tree has to be given one
  by the image.

## Not yet there

- **A release decision.** The gate's report, `generated/profiles/virtboard-lab-v0/BOARD-REPORT.md`, asks five questions. Two are answered: the composition
  holds, and the probes pass. Three are open: the processor's version 3 waits for its decision, a reader found five rules that the serial port's model
  breaks (`P5-BOARD.22`), and nobody has decided to release the board.
- **An independent review.** Two reviewers read the first board against its manuals and found faults. Nobody has done so here.
- **A trace or a snapshot of a run.** The runner has both for the processor alone.
- **archogen's own program.** The board was made for its first machine. Its test program has not run here yet: it does not set the serial port's
  format, which a real 16550 needs, and its next version will.

## What the board never owed

Its own specification, an encoding space, and a reference model. And it does not claim to be QEMU's machine: no run was compared with QEMU.
