# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads.

| What | Where | What it shows |
| --- | --- | --- |
| 10 predicted steps in 2 files, each replayed by a test | `profiles/atmega328p-comparator-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 40 checks, two for each rule | `crates/semulith-board/src/atmega328p_comparator/checks.rs` | the model keeps each promise, and a block that breaks it is caught |
| every address among the devices, both ways | `crates/semulith-board/src/atmega328p_comparator/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| random voltages and stores | `crates/semulith-board/src/atmega328p_comparator/tests.rs` | the list of all answers, and Table 23-2 told a second time |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
