# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads, and cycles.

| What | Where | What it shows |
| --- | --- | --- |
| 15 predicted steps in 3 files, each replayed by a test | `profiles/atmega328p-converter-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 74 checks, two for each rule | `crates/semulith-board/src/atmega328p_converter/checks.rs` | the model keeps each promise, and a block that breaks it is caught |
| every address among the devices, both ways | `crates/semulith-board/src/atmega328p_converter/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| random starts, rates, channels and voltages | `crates/semulith-board/src/atmega328p_converter/tests.rs` | the times of Table 24-1, worked out as numbers of cycles, and the formula of §24.7 |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
