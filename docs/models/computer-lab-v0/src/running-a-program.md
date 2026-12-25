# Running a program

A program runs on this board as on the [second one](../../virtboard-lab-v0/src/running-a-program.md), and that page describes the command, the ways
a run ends, and typing. This page is about the disk and the interrupts.

```text
$ dd if=/dev/zero of=my.img bs=1M count=16
$ cargo run --release -p semulith-cli -- board run program.elf --board computer-lab-v0 --disk my.img
```

## The disk is a file

The file holds the disk's sectors, 512 bytes each, one after another, as `mkfs` writes them. So the host's own tools can make a disk before a run and look
at it afterwards.

- The command reads the file before the start and writes it when the run ends, with what the program had flushed. What was not flushed is lost with
  the power, and the command says how many sectors that were.
- A run that is cut off leaves the file as it was, and so does a run that changed nothing.
- If somebody else changed the file meanwhile, the command says so and leaves it alone.
- `--disk-read-only FILE` gives a disk that no program can write.
- With `--restarts N`, a program that asks for a reset starts again and finds the disk as it left it.

A whole Linux that starts from such a disk is in `systems/alpine-on-computer/`:

```text
$ python3 scripts/linux_system.py --fetch alpine-on-computer
$ python3 scripts/linux_system.py --build alpine-on-computer
$ python3 scripts/linux_system.py --run alpine-on-computer
```

## What a driver should know

- **The disk is at `0x1000_1000`, and it is source 1.** It has the registers of VIRTIO 1.2 over memory, version 2. A driver for the older form,
  version 1, does not work.
- **Accept `VIRTIO_F_VERSION_1`,** or the disk refuses the features.
- **Flush what must last.** The disk offers `VIRTIO_BLK_F_FLUSH`, so a finished write may still be lost with the power.
- **Do not wait in a loop for a fixed number of instructions.** A request takes 1,000 ticks or more. Sleep with `wfi` until the interrupt comes.
- **Finish an interrupt in two places.** Tell the disk (`InterruptACK`) and then the controller (the complete register). Without the second,
  that source never interrupts again.
- **The disk writes your memory.** Nothing that a program holds in RAM is safe from a request that points at it, and a reservation from `lr` ends when the disk
  writes to its bytes.

## What a driver should know about the controller

It is at `0x0c00_0000` and takes words alone. Context 0 is the hart in machine mode, context 1 in supervisor mode. The serial port is source 10.
After a reset every priority, enable bit and threshold is 0, so nothing interrupts until a program sets them.
