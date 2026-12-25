# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads and the levels it drives.

| What | Where | What it shows |
| --- | --- | --- |
| 22 predicted steps in four files, each replayed by a test | `profiles/riscv-plic-lab-v0/expectations/` | the model agrees with values derived from the specification |
| 60 checks, two for each rule | `crates/semulith-board/src/plic/checks.rs` | the model keeps each promise, and a block that breaks it is caught |
| a random comparison with a plain second account | `crates/semulith-board/src/plic/tests.rs` | 40,000 uses of 70 sources and two contexts, each compared in full |
| one further test | the same file | the laboratory's count of stray accesses survives a reset |

`cargo test -p semulith-board` runs them all.

**What it does not show:** an operating system's driver. Small programs use the block on `computer-lab-v0`, and no
operating system has run there yet.
