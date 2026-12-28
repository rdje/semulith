# What the materials do not contain

## Absent by design

- **No screen, no keyboard.** The machine is used over its serial line and over the network.
- **One disk and one network card, at one place each.** QEMU's machine has eight places for virtio devices. A driver that looks at the other six
  gets an access fault there, so the machine's description must name the two.
- **Nobody at the other end of the network.** What arrives is an input of the run, and what leaves is recorded. The board does not reach this computer's own network.
- **No speed of a real disk.** One request is served every 1,000 ticks, whatever its size. The number was chosen so that a program sees a disk that is busy.
- **No atomic operation on a device.** The processor's contract gives atomic reads to main memory alone.
- **One hart, and one cold reset.** A program that asks for a reset ends the run, and `--restarts` starts it again.
- **No boot ROM.** A program starts at its image's entry with every register 0. A boot loader that expects a device tree has to be given one
  by the image.

## Not yet there

- **A recorded run of an operating system.** Linux starts from this board's disk and passes three workloads (`systems/alpine-on-computer/`). That was seen while the system was made. A run on record, from a
  landed commit and with every hash, is still to come.
- **A release decision.** The gate's report, `generated/profiles/computer-lab-v0/BOARD-REPORT.md`, asks five questions. Three are answered: the devices,
  the composition and the firmware. The processor's third version waits for a decision of its own, and the board's decision comes after that.
- **A disk that fails.** The device can report an error, and nothing on the board makes it do so for a chosen sector.
- **A trace of a run.** The runner has one for the processor alone.

## What the board never owed

Its own specification, an encoding space, and a reference model. And it does not claim to be QEMU's machine: no run was compared with QEMU.
