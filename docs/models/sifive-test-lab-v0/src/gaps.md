# What the materials do not contain

## What the source leaves open

Three rules are open points: what the machine's reset sets back, an access of 1 or 8 bytes, and what the program still does after it has asked
for the end. [`virtboard-lab-v0`](../../virtboard-lab-v0/src/the-verdict.md) answers them with `D-VIRT-RESET`, `D-VIRT-ACCESS-POLICY` and
`D-VIRT-END`: the run ends with the instruction that asked for it. A program that asks twice is held to its first request, so a later success
cannot undo a failure.

## What the unit does not have

- **A published specification.** If one appears, it becomes the source, and each rule is read against it again.
- **A reset of the machine.** The device passes the request on. This board has a cold reset only, so the run ends there, and whoever runs it starts it again.
- **A comparison with QEMU.** The rules come from QEMU's source, so running QEMU beside the model would show that the text was read
  correctly, and nothing about another machine. It has not been done.
