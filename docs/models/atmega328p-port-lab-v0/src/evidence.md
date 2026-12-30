# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads and the levels of pins.

| What | Where | What it shows |
| --- | --- | --- |
| 16 predicted steps in 4 files, each replayed by a test | `profiles/atmega328p-port-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 46 checks, two for each rule | `crates/semulith-board/src/atmega328p_port/checks.rs` | the model keeps each promise, and a port that breaks it is caught |
| every address among the devices, both ways | `crates/semulith-board/src/atmega328p_port/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| every combination of what a pin depends on | `crates/semulith-board/src/atmega328p_port/tests.rs` | a second account of the rules gives the same pin |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
