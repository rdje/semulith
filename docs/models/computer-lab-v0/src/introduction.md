# Introduction

`computer-lab-v0` is the project's third **board**, the first that keeps something when it is switched off, and one that can talk to another
machine. It is the [second board](../../virtboard-lab-v0/src/introduction.md) with three more devices: an
[interrupt controller](../../riscv-plic-lab-v0/src/introduction.md), a [disk](../../virtio-blk-lab-v0/src/introduction.md) and a
[network card](../../virtio-net-lab-v0/src/introduction.md). The rest is the same: one hart of `rv64gc-lab-v0`, 128 MiB of RAM, a serial port, a timer block and a test device, at the same addresses.

Two things are new for a program. A device can interrupt it, so it need not ask again and again. And the disk and the network card read and
write memory by themselves, while the program does something else.

It was made for the workloads in `systems/headless-suite-v0.sexp`: an operating system that starts from a disk, changes a file, and finds
the change after a restart. Its addresses and interrupt numbers are those of QEMU's RISC-V `virt` machine, so a driver written for that machine finds
the parts it knows. It is not that machine: `DOSSIER.md` has a table of the differences.

The definition is `profiles/computer-lab-v0/board.sexp`. It pins versions, not names: the processor by unit, version and dossier digest, and
each device by its material, revision and digest.

> **Status: experimental.** Nobody has decided to release the board, and its processor's version 3 is in preparation. A composition can never
> outrank its processor.
