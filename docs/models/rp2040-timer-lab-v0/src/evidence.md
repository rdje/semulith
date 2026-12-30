# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads and interrupt lines.

| What | Where | What it shows |
| --- | --- | --- |
| 10 predicted steps in 2 files, each replayed by a test | `profiles/rp2040-timer-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 64 checks, two for each rule | `crates/semulith-board/src/rp2040_timer/checks.rs` | the model keeps each promise, and a timer that breaks it is caught |
| every address of the block, both ways and in every width | `crates/semulith-board/src/rp2040_timer/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| ten thousand random steps beside a second account of the rules | `crates/semulith-board/src/rp2040_timer/tests.rs` | time, alarms and lines are the same after each step |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
