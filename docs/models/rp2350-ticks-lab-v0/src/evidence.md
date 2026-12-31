# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads and the ticks that it makes.

| What | Where | What it shows |
| --- | --- | --- |
| 13 predicted steps in 3 files, each replayed by a test | `profiles/rp2350-ticks-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 40 checks, two for each rule | `crates/semulith-board/src/rp2350_ticks/checks.rs` | the model keeps each promise, and a block that breaks it is caught |
| every address of the block, both ways and in every width | `crates/semulith-board/src/rp2350_ticks/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| 20,000 random steps beside a second account | `crates/semulith-board/src/rp2350_ticks/tests.rs` | both agree on every tick and every register |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
