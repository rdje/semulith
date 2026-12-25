# DOSSIER — `computer-lab-v0` (EXPERIMENTAL)

The third board, and the first that keeps something and talks to others: one **`rv64gc-lab-v0`** hart, 128 MiB of RAM and six devices. It is the
[second board](../virtboard-lab-v0/DOSSIER.md) with an interrupt controller, a disk and a network card. Its serial port, its disk and its
card can interrupt the processor, and the last two read and write memory by themselves. Opened by `P7-COMPUTER.2` (`2026-12-24`,
[`docs/tasks/P7-COMPUTER.md`](../../docs/tasks/P7-COMPUTER.md)), for the workloads in
[`systems/headless-suite-v0.sexp`](../../systems/headless-suite-v0.sexp). Its addresses and the numbers of its interrupts are those of QEMU's
RISC-V `virt` machine, so a driver written for that machine finds the parts it knows.

> **Claim scope.** EXPERIMENTAL. The board is defined, judged against the processor's contract, and runs programs from Rust
> (`crates/semulith-board/src/computer.rs`) and from the command line, and its firmware probes pass. Linux starts from its disk
> ([`systems/alpine-on-computer/`](../../systems/alpine-on-computer/system.sexp)); no such run is on record yet.
> No decision releases it.

## The canonical definition

[`board.sexp`](board.sexp) is the source, checked against [`schema/board.sexp`](../../schema/board.sexp). It pins each part by version and digest.

| Part | Unit | Its source |
| --- | --- | --- |
| processor | `rv64gc-lab-v0` version 3, contract `rv64gc-lab-env-v7` | its own dossier |
| `uart0`, the serial port | `tl16c550c-lab-v0` | TI's data sheet `SLLS177I` |
| `clint0`, the timer and the software interrupt | `sifive-clint-lab-v0` | FU540-C000 manual v1p5, chapter 9 |
| `test0`, by which a program ends its run | `sifive-test-lab-v0` | QEMU's `sifive_test.c` |
| `plic0`, the interrupt controller | `riscv-plic-lab-v0` | RISC-V's PLIC specification 1.0.0 |
| `disk0`, the disk | `virtio-blk-lab-v0` | VIRTIO 1.2 |
| `net0`, the network card | `virtio-net-lab-v0` | VIRTIO 1.2 |

`make sources` generates from it the address map ([`map.md`](../../generated/profiles/computer-lab-v0/map.md)), the hardware description
([`hardware.sexp`](../../generated/profiles/computer-lab-v0/hardware.sexp)), the four composed catalogues and the export for a compatibility checker
([`platform.sexp`](../../generated/profiles/computer-lab-v0/platform.sexp)). None of them is tracked.

## What it shares with the second board

The processor, RAM, the serial port with its line, the clock, the timer block, the test device, and all their addresses (`D-COMP-LIKE-VIRTBOARD`).
The model holds a second board and adds to it, so the two cannot drift apart. The [second board's dossier](../virtboard-lab-v0/DOSSIER.md) says how
time passes, how a run ends, and what a program should know about the serial port. The rest of this page is what is new.

## How a device interrupts

A device raises its line. The controller's registers say how urgent each source is and which of its two contexts may take it. Context 0 is the
hart in machine mode, context 1 the hart in supervisor mode, as Linux uses it.

| Source | Device |
| --- | --- |
| 1 | the disk |
| 2 | the network card |
| 10 | the serial port |
| 3 to 9 and 11 to 95 | nothing |

The hart sees a line's change before its next step (`D-COMP-PLIC-SILENCES`). A program takes the interrupt in four steps: it reads the claim register, which names the
source; serves the device, so that its line falls; and writes the number back. A program that forgets to write it back gets no further
interrupt from that source.

## How the disk works

A program describes its requests in memory and tells the disk with one store. From then on the disk looks at the list each 1,000 ticks, 100
microseconds of the machine's time, and carries out one request each time until it finds none (`D-COMP-DISK-TIME`). So a program sees a disk that is busy for a
while, and every run is still the same, tick for tick. The number says nothing about a real disk's speed.

The disk writes RAM between two steps of the hart, and the board tells the hart which bytes it wrote (`D-COMP-DEVICE-MEMORY`). That matters to a program
that takes a lock with `lr` and `sc`: if the disk wrote to the reserved bytes in between, `sc` fails, as the architecture demands. RAM is
all that the disk reaches. A request that points anywhere else stops the disk until a driver resets it.

## How the network works

A driver puts a packet in memory and tells the card with one store. The card looks at its list each 1,000 ticks and sends one packet each time
(`D-COMP-NET-TIME`). For what arrives, a driver keeps empty buffers ready. A packet that finds none is lost, as on a real network.

**Who is at the other end is outside the board.** What comes from there is an input of the run, like the characters on the serial line: a list of
packets, each with the tick at which it arrives (`D-COMP-NET-WIRE`). The same list gives the same run. A packet needs at least 1,000 ticks from one end
to the other. So another program can play the other machine and be asked once in that time, and no answer of it can come too late.

`semulith board run --other-machine COMMAND` starts that program, and `--network-record FILE` writes down what passed
([how](../../docs/models/computer-lab-v0/src/running-a-program.md)). There is no firmware probe for the card yet (`P7-COMPUTER.4`).

## How to run a program on it

```text
$ dd if=/dev/zero of=my.img bs=1M count=16
$ cargo run --release -p semulith-cli -- board run program.elf --board computer-lab-v0 --disk my.img
```

The file is the disk, sector after sector, as `mkfs` writes one. The command reads it before the start and writes it when it ends, with what the
program had flushed. What was not flushed is lost with the power, and the command says how many sectors that were. A run that is cut off leaves
the file as it was, and so does a run that changed nothing. If somebody else changed the file meanwhile, the command says so and leaves it alone.

`--disk-read-only FILE` gives a disk that no program can write. Without either the disk has no sectors. `--restarts N` lets a program that asks for a
reset start again, and it finds the disk as it left it. The [book](../../docs/models/computer-lab-v0/src/running-a-program.md) says what a
driver should know, and the [second board's](../../docs/models/virtboard-lab-v0/src/running-a-program.md) describes the other options.

A program that sleeps until a device wakes it has not ended while the disk works, a character is on its way, or a script or a person may still type.

## What outlasts what

| | RAM and the devices' registers | what a flush made stable | what was written since |
| --- | --- | --- | --- |
| a reset that the program asked for | gone | stays | stays |
| the power goes | gone | stays | gone |

The power goes when a run ends without a request for a reset, for instance as a program says that it has finished. A program that forgets to flush
loses data here, as it may on hardware (`D-COMP-DISK-POWER`).

## Where it differs from QEMU's machine

The [second board's table](../virtboard-lab-v0/DOSSIER.md) holds here too, but for the interrupt controller and the first of the disks. And:

| Point | Here | QEMU `virt`, commit `9c88811b` |
| --- | --- | --- |
| places for virtio devices | two, the disk at `0x1000_1000` and the card at `0x1000_2000` | eight, from `0x1000_1000` to `0x1000_8fff` |
| when the disk and the card work | at fixed ticks | when the host does |

## Dossier status

| Document | Status |
| --- | --- |
| `board.sexp` | the definition: ten assumptions of the processor claimed, 82 open points of the devices answered |
| [`COMPOSITION-VERDICT.md`](COMPOSITION-VERDICT.md) | ACCEPTED, decided again at every commit by BOARD-VERDICT |
| the board in Rust | `crates/semulith-board/src/computer.rs`, with 203 of the laboratory's 210 programs run on it, five of them with the timer set first |
| `semulith board run --board computer-lab-v0` | runs a file on it, with a disk from the host |
| `probes/` | three firmware probes, run by `semulith board probe --board computer-lab-v0` with the second board's five |
| its book | [`docs/models/computer-lab-v0/`](../../docs/models/computer-lab-v0/src/introduction.md) |
| a gate's report, a release decision | to come |
