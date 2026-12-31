# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads and the parts that are in reset.

| What | Where | What it shows |
| --- | --- | --- |
| 19 predicted steps in 2 files, each replayed by a test | `profiles/rp2350-psm-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 52 checks, two for each rule | `crates/semulith-board/src/rp2350_psm/checks.rs` | the model keeps each promise, and a state machine that breaks it is caught |
| every address of the block, both ways and in every width | `crates/semulith-board/src/rp2350_psm/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| random steps beside a second account of the rules | `crates/semulith-board/src/rp2350_psm/tests.rs` | the parts that are out of reset are the same after each step |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
