# The firmware probes

A probe is a small program that finds the board's devices and uses them, as a first driver would. The board has four,
in `profiles/netboard-lab-v0/probes/`:

| Probe | What it does |
| --- | --- |
| `serial` | recognises the serial port by the values a reset leaves, prints, and sends back what it receives |
| `network` | recognises the network chip, checks the link, sets an address, receives one frame and answers it |
| `loopback` | runs a driver's self-test: the network chip sends a frame to itself through its PHY, and none reaches the wire |
| `refusals` | goes one step past each end of RAM, and asks the devices for accesses they must refuse |

Each probe is two authored files. `<name>.s` is the program. `<name>.probe.sexp` lists every access it makes outside RAM, in order,
with the answer the datasheet or a board decision requires, and the reason. It was written before the program first ran
(EVD-05). `make sources` assembles the programs and turns both files into one Rust table.

## Whose fault is a failure?

A run stops at the first difference. The judge (`crates/semulith-board/src/probe.rs`) gives it one of four classes, by where it
appears:

| What differs | Class | Owner |
| --- | --- | --- |
| an answer no contract allows, such as a 33-bit value for a 32-bit load | contract | `rv64gc-lab-env-v7` |
| an access the probe does not list, though every answer until then was right | CPU | `rv64gc-lab-v0` |
| a device's answer, and the device alone gives a wrong one too | device | that device's unit |
| a device's answer, and the device alone gives the right one | composition | `netboard-lab-v0` |
| what RAM returns | composition | `netboard-lab-v0` |
| only the registers or the end of the program | CPU | `rv64gc-lab-v0` |

"The device alone" is the step that separates a device from its board. Beside the board, the judge runs a second device of each kind
with no board around it, and gives it the same accesses. For what left on a wire, that device decides too.

A finding says what was seen, what should have been, and where that is written:

```text
device issue, owner sifive-uart-lab-v0, after 8 device accesses: Load { width: W, addr: 10010018 } got Ok(Load(120)),
not Ok(Load(121)) (FU540-C000 v1p5 §13.9, Table 58)
```

## How the judge was tried

A judge that always blames someone proves little, so faults were planted. The tests put one fault in each part at every
listed access, 632 runs in all, and each is given to the part that has it. Fourteen defects were also written into the real sources, one
at a time: four in the processor, four in the devices, five in the board and one in the contract. All fourteen went to the right owner.

Two mistakes were found on the way. The first run of `refusals` stopped at a misaligned load: its list expected the board to
refuse it, but the processor must trap before it asks (`OB-GC-FAULT-PRIORITY-V2`), so the list was corrected. And one defect
in the board's address decoder was first blamed on the processor, because the judge used that same decoder. The judge now has
its own arithmetic.

What this does not show: a probe checks the accesses it makes and no others, and a mistake in a probe's own list is reported as
one of the four classes too. The source printed with a finding is where to check that.
