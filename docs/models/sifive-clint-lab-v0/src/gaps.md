# What the materials do not contain

## What the sources leave open

Six rules are open points: how many harts there are, how long a tick is, what `mtimecmp` holds after power-on, how soon the interrupt follows
the comparison, accesses of another width, and reserved offsets. The dossier's `DOSSIER.md` lists what the model does for each. The board
answers each with exactly one decision; on [`virtboard-lab-v0`](../../virtboard-lab-v0/src/the-verdict.md) these are
`D-VIRT-TIME` and `D-VIRT-ACCESS-POLICY` for two each, `D-VIRT-HARTS` and `D-VIRT-RESET` for one each.

One answer is a choice against convenience. `mtimecmp` starts at 0, so a program that enables the timer interrupt before it sets a time is
interrupted at once. The largest value would hide that mistake here and let it show on a machine.

## What the model does not have

- **A clock.** The board says when a tick has passed.
- **More than one hart, in use.** The model has as many harts as its board says. The one board that uses it has one, so a
  software interrupt from one hart to another was tried in tests only.
- **The RISC-V ACLINT specification.** It describes a successor with the same registers in another arrangement. This unit makes no claim about it.
