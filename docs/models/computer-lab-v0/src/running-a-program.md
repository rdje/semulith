# Running a program

A program runs on this board as on the [second one](../../virtboard-lab-v0/src/running-a-program.md), and that page describes the command, the ways
a run ends, and typing. This page is about the disk, the network and the interrupts.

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

## Stopping a run with a disk or a network

The [second board's page](../../virtboard-lab-v0/src/running-a-program.md) shows how to stop a run and go on later. Two things are special here.

- **The disk is in the snapshot.** The file that `--disk` names stays as it was when the run stops, and the process that ends the run writes it. Name it again when you go on, unchanged. If you leave it out the run goes on
  all the same, and the command says that nobody keeps what is on the disk.
- **The other machine is not.** It is a program with a state of its own. Record a whole run with `--network-record`, and stop and go on with `--network-replay`. What is left of the recording is in the snapshot.

When a run stops, the command says what was under way: a request to the disk, a packet, a timer.

## Another program is the other machine

```text
$ cargo run --release -p semulith-cli -- board run program.elf --board computer-lab-v0 \
    --other-machine "python3 echo.py" --network-record my.network
```

The command starts the program, and the two talk in lines, over its input and its output. This is all of `echo.py`, which sends each packet back:

```python
for line in open(0):
    what, tick, *packet = line.split()
    if what == 'packet':
        print('packet', int(tick) + 1000, *packet)
    if what == 'now':
        print('wait', flush=True)
```

The command says `start 1` when the machine starts (`start 2` after a reset), `packet TICK BYTES` for each packet that left the machine, in hexadecimal, and then `now TICK`.
It waits for the answer: `packet TICK BYTES` for each packet that is to reach the machine, and `wait`. `wait TICK` asks to be asked again at that tick, even if the
machine has sent nothing.

- **All times are the machine's,** in ticks since its start, 10,000,000 in a second. How fast this computer is, or the program, changes nothing in a run.
- **A packet needs 1,000 ticks or more.** The answer to one that left at 1,077 arrives at 2,077 or later. One that would come too late ends the run.
- **A packet is an Ethernet frame** of 14 to 1514 bytes, from its destination address to the end of its data.
- **The program's exit status counts.** Its input ends when the run does. A program that did not receive what it should have ends with another status than 0, and
  the command then does too.
- **`--network-record FILE`** writes a line for each packet that left (`sent`) and arrived (`arrives`). **`--network-replay FILE`** gives the same run again
  without the program, and ends it if the machine sends anything else than it did then.
- Without any of these nobody is at the other end, and the command says how many packets went there.

A whole Linux on such a network is in `systems/alpine-net-on-computer/`. Its other machine is `scripts/linux_network.py`, which speaks ARP, IPv4, DHCP, TCP and HTTP, checks each packet and
loses some on purpose. A recording becomes a file for Wireshark or `tcpdump` with `python3 scripts/linux_network.py --pcap my.network my.pcap`.

Neither end is this computer's own network. Whether a program on the machine may talk to the world is up to the program that is the other machine.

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

## What a driver should know about the network card

- **The card is at `0x1000_2000`, and it is source 2.** Its registers are those of the disk, and its identifier is 1.
- **Queue 0 receives and queue 1 sends.** Each packet has a header of 12 bytes before it. When the card writes it, only its last field is not 0: `num_buffers` is 1.
- **Give the card empty buffers before you need them,** of 1,526 bytes or more. A packet that finds none is lost.
- **The card sends one packet in 1,000 ticks,** in the order in which they were offered.
- **It has an address of its own,** `02:53:45:4d:4c:01`, if you accept `VIRTIO_NET_F_MAC`. It does not look at the addresses of what arrives: you get every packet.

## What a driver should know about the controller

It is at `0x0c00_0000` and takes words alone. Context 0 is the hart in machine mode, context 1 in supervisor mode. The serial port is source 10.
After a reset every priority, enable bit and threshold is 0, so nothing interrupts until a program sets them.
