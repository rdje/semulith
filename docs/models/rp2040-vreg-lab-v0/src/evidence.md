# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads and whether the chip is held in reset.

| What | Where | What it shows |
| --- | --- | --- |
| 22 predicted steps in 3 files, each replayed by a test | `profiles/rp2040-vreg-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 80 checks, two for each rule | `crates/semulith-board/src/rp2040_vreg/checks.rs` | the model keeps each promise, and a regulator that breaks it is caught |
| every address of the block, both ways and in every width | `crates/semulith-board/src/rp2040_vreg/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| a voltage that jumps at random, beside a second account of the rules | `crates/semulith-board/src/rp2040_vreg/tests.rs` | the chip is held in reset by the same cause after each step |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
