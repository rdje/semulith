# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads and the clocks that each timer gets.

| What | Where | What it shows |
| --- | --- | --- |
| 14 predicted steps in 4 files, each replayed by a test | `profiles/atmega328p-prescaler-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 36 checks, two for each rule | `crates/semulith-board/src/atmega328p_prescaler/checks.rs` | the model keeps each promise, and a block that breaks it is caught |
| every address among the devices, both ways | `crates/semulith-board/src/atmega328p_prescaler/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| random stretches of time and random pins | `crates/semulith-board/src/atmega328p_prescaler/tests.rs` | divisions and a list of edges give the same number of clocks |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
