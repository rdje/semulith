# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads and who is let through.

| What | Where | What it shows |
| --- | --- | --- |
| 10 predicted steps in 2 files, each replayed by a test | `profiles/rp2040-busctrl-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 48 checks, two for each rule | `crates/semulith-board/src/rp2040_busctrl/checks.rs` | the model keeps each promise, and an arbiter that breaks it is caught |
| every address of the block, both ways and in every width | `crates/semulith-board/src/rp2040_busctrl/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| random wishes of four masters beside a second account of the rules | `crates/semulith-board/src/rp2040_busctrl/tests.rs` | the same master is let through each time, and the counters agree |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
