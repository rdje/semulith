# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads, ticks and resets.

| What | Where | What it shows |
| --- | --- | --- |
| 12 predicted steps in 3 files, each replayed by a test | `profiles/rp2040-watchdog-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 64 checks, two for each rule | `crates/semulith-board/src/rp2040_watchdog/checks.rs` | the model keeps each promise, and a watchdog that breaks it is caught |
| every address of the block, both ways and in every width | `crates/semulith-board/src/rp2040_watchdog/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| twenty thousand random steps beside a second account of the rules | `crates/semulith-board/src/rp2040_watchdog/tests.rs` | ticks, counter and resets are the same after each step |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
