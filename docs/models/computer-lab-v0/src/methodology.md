# The method: a board on which devices act

**1. Start from what the machine must do.** The workloads were written down before the two new devices: start from a disk, keep a file, report a disk's error.
They say what the board is for, and what it can leave out.

**2. Dossier each device first.** The interrupt controller comes from RISC-V's own specification and the disk from VIRTIO 1.2. Each was predicted,
modelled and checked alone. They leave 13 and 21 points open, and the board answers each once. With the three older devices that makes 57. The network
card came later, also from VIRTIO 1.2, and leaves 25 more.

**3. Repair the contract before composing.** The processor's contract said that nothing but the hart writes memory. A disk does. With the old contract a
program could have taken a lock with `lr` and `sc` although the disk had written to it in between. Version 7 states what such a device owes the hart, and the
board tells the hart each address and length that the disk wrote.

**4. Add to a board, do not copy it.** The model holds a second board and adds three devices to it. So whatever is repaired there is repaired here.

**5. Let things happen between two steps only.** The disk and the card work at fixed ticks, and every interrupt line changes between two instructions. Two
runs of one program with one disk and the same packets are the same, tick for tick.

**6. Run what already existed.** 203 of the laboratory's 210 programs run on the board, five of them with the timer set first. The other seven
need what no board has, or nothing at an address where this one has a device.

**7. Probe it, and judge the devices that act.** Three new programs use what is new ([The firmware probes](the-probes.md)). Their lists of answers come from the
specifications and from counting the program's text, and no model runs for that.
