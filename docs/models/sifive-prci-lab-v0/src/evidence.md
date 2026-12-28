# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads and the clock it gives.

| What | Where | What it shows |
| --- | --- | --- |
| 12 predicted steps in 3 files, each replayed by a test | `profiles/sifive-prci-lab-v0/expectations/` | the model agrees with values derived from the manual |
| 50 checks, two for each rule | `crates/semulith-board/src/prci/checks.rs` | the model keeps each promise, and a block that breaks it is caught |
| 40,000 random settings, against an account in fractions | `crates/semulith-board/src/prci/tests.rs` | the clock follows the settings, also where they are not allowed |
| every word of the block, both ways | the same file | the model answers where `registers.sexp` has a register, and nowhere else |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
