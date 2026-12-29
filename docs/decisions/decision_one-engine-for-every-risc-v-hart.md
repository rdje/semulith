# One engine runs every RISC-V hart

- **Type:** `decision`
- **Date:** `2026-12-29`
- **Status:** `active`
- **Owner / source:** the workflow, for `MCU-FE310.1` (the user's word of `2026-12-25`: as many processors and boards as possible)

## The fact / decision

`crates/semulith-core/src/exec_rv64gc.rs` is the evaluator of each privileged RISC-V processor
of this project. A processor is a type that implements `Hart`
(`crates/semulith-core/src/hart.rs`), and it adds only data: its width, its instruction table,
its registers, and whether it protects physical memory. No second evaluator is written for a
second processor.

## Why

What the evaluator does with a hart was built and tested over many slices on one processor: the
order of the reasons for a trap, a reservation, a waiting hart, an interrupt between two
instructions. A copy for 32 bits would need all of it again, and a fault repaired in one of them
would stay in the other.

Three things in the evaluator belonged to the 64-bit processor: the width of a register, the
instruction table and the type of the state. They are the trait's now. A value inside the
evaluator stays 64 bits wide. One that is as wide as a register is held with its sign, so that
both comparisons are right at each width.

Rejected: **a second evaluator** for 32 bits, for the reason above. **A width that is looked up
in each step**: the compiler makes one version of the evaluator for each hart instead, and the
64-bit one stays nearly what it was.

The price was measured on 400,000,000 steps of a Linux start: 4.0 % more instructions of the
host for each step, and 3.5 % more cycles. The console, the processor's state and the memory at
the end were the same to the byte.

## How to apply

- A further RISC-V processor gets its profile, its generated tables and a `Hart`. If the
  evaluator needs a change for it, the change is a property of the trait with a default that
  leaves the others as they are.
- A processor that is not RISC-V, such as the DSP56300, has its own engine. This record says
  nothing of it.
- The speed that is wanted later will not come from this evaluator. It stays the judge of
  whatever is faster.
