# The firmware probes

A probe is a small program that finds the board's devices and uses them, as a first driver would. This board has four of its own, in
`profiles/computer-lab-v0/probes/`:

| Probe | What it does |
| --- | --- |
| `disk` | finds the disk, reads a sector, writes one and flushes it, and writes one more without a flush |
| `interrupts` | follows an interrupt from the serial port through the controller to machine mode, and to the signal for supervisor mode |
| `network` | finds the network card, loses a packet for which it has no buffer, receives one, sends one and receives the answer |
| `bounds` | asks the controller, the disk and the card for accesses they must refuse, and looks where nothing is |

The [second board's five](../../virtboard-lab-v0/src/the-probes.md) run here too, since what they use is the same. `semulith board probe --board computer-lab-v0`
runs all nine. The four make 146 accesses outside RAM. `<name>.probe.sexp` lists each one, in order, with the step at which it is made, the answer it must
get and where that is written. The steps are counted from the program's text, and no model runs for that.

## Judging a device that acts by itself

Until this board, only the program did anything, so the judge compared its accesses. The disk and the network card work between two instructions of the program. So a
list says four things more:

- **What a device writes to RAM:** the step, the address and every byte.
- **What each interrupt line does,** and at which step.
- **The disk before and after,** with its power and without. The sector that was not flushed must be back to what it held before.
- **What passes on the wire:** which packet arrives and when, and which must leave, with its moment and every byte.

Beside the board, each device runs alone on the same clock with the same accesses. If the lone device is wrong too, the device is at fault. If it is right,
the board joined it wrongly. The lone controller hears the lines that the list names, never those that the lone disk drives. Otherwise one fault in the disk would
show in both, and the controller might be blamed. The lone card has a wire of its own, which brings the packets that the list names.

## How the judge was tried

One fault of each kind was planted at each listed access, and each went to the part that had it. Then 52 defects were written into the sources,
one at a time:

- 34 in the board, the devices and the processor. Each was given to the right owner. One of them is a disk that writes memory without telling the hart, so that
  `sc` succeeds where it must fail.
- 18 in the judge itself, for instance that it does not look at RAM. Its own tests saw each.

What the probes do not show: no request to the disk has many parts, no two are open at once, and none fails; no two packets wait to be sent. The device's own tests have
those.
