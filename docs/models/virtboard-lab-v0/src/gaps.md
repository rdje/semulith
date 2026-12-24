# What the materials do not contain

## Absent by design

- **No interrupt controller.** The timer block reaches the hart directly. The serial port's interrupt pin is unconnected and declared so, and
  drivers poll. The processor's two external levels stay low.
- **No storage and no network.** A program brings its data with it, as Linux does with an initial RAM disk.
- **One reset, a cold one.** A program that asks for a reset ends the run, and whoever runs it starts it again.
- **No boot ROM.** A program starts at its image's entry with every register 0. A boot loader that expects a device tree has to be given one
  by the image.

## Not yet there

- **A gate report.** The first board has one, `BOARD-REPORT.md`, with five questions. This board has the answers to three of them (its composition
  holds, its probes pass, its devices' checks run), but no report puts them together and no release decision accepts the board.
- **An independent review.** Two reviewers read the first board against its manuals and found faults. Nobody has done so here.
- **A trace or a snapshot of a run.** The runner has both for the processor alone.
- **archogen's own program.** The board was made for its first machine. Its test program has not run here yet: it does not set the serial port's
  format, which a real 16550 needs, and its next version will.

## What the board never owed

Its own specification, an encoding space, and a reference model. And it does not claim to be QEMU's machine: no run was compared with QEMU.
