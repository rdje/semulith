# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads and the parts that it holds.

| What | Where | What it shows |
| --- | --- | --- |
| 13 predicted steps in 2 files, each replayed by a test | `profiles/rp2040-resets-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 34 checks, two for each rule | `crates/semulith-board/src/rp2040_resets/checks.rs` | the model keeps each promise, and a block that breaks it is caught |
| every address of the block, both ways and in every width | `crates/semulith-board/src/rp2040_resets/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
