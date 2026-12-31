# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads and resets.

| What | Where | What it shows |
| --- | --- | --- |
| 9 predicted steps in 2 files, each replayed by a test | `profiles/rp2350-watchdog-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 54 checks, two for each rule | `crates/semulith-board/src/rp2350_watchdog/checks.rs` | the model keeps each promise, and a watchdog that breaks it is caught |
| every address of the block, both ways and in every width | `crates/semulith-board/src/rp2350_watchdog/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| twenty thousand random steps beside a second account of the rules | `crates/semulith-board/src/rp2350_watchdog/tests.rs` | counter, reasons and resets are the same after each step |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
