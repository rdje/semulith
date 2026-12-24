# The firmware probes

A probe is a small program that finds the board's devices and uses them, as a first driver would. This board has five, in
`profiles/virtboard-lab-v0/probes/`:

| Probe | What it does |
| --- | --- |
| `serial` | recognises the port by what a reset leaves, sets its format and its rate, prints, and sends back what it receives |
| `loopback` | joins the port's output to its input, as a driver does to find the part, and checks the modem lines |
| `timer` | reads the clock, sets a time, sleeps, and is woken by the timer and then by a software interrupt |
| `refusals` | goes one step past each end of RAM, and asks each device for accesses it must refuse |
| `power-off` | shows that an unknown request does nothing, then ends the run |

`semulith board probe --board virtboard-lab-v0` runs them. Together they make 75 accesses outside RAM. `<name>.probe.sexp` lists each one, in
order, with the answer it must get and where that is written. The lists were made before the programs first ran.

## Whose fault is a failure?

The judge is the [first board's](../../netboard-lab-v0/src/the-probes.md): a run stops at the first difference, and the difference belongs to the
contract, the processor, a device or the composition. This board has a clock, so three things more are judged:

- **When.** Each access states the step at which it is made. An access in another step is the processor's fault, for instance when a waiting hart
  never wakes.
- **What the board hands the processor between two steps.** These are the interrupt levels and the time.
- **The request that ends the run,** and that it is made once.

Beside the board, each device runs alone on the same clock with the same accesses. If the lone device gives the wrong answer too, the
device is at fault. If it gives the right one, the board joined it wrongly.

## How the judge was tried

Faults were planted at each of the listed accesses, 288 runs for this board, and each was given to the part that had it. Then
17 defects were written into the real sources, one at a time: in the processor, the three devices, the board and the contract. All 17 went to
the right owner.

What the probes found:

- **In the board:** it raised the terminal's lines after the reset instead of before its end, so the first read of the modem status showed changes that never
  happened. A test had masked those bits. The board is repaired, and the test looks at them.
- **In the probes:** two of the 75 step numbers had been counted wrongly by hand. A script now counts them from the program's text, and runs no model.

What they do not show: no probe fetches an instruction or walks a page table through a device's region, and a probe checks the accesses it
makes and no others.
