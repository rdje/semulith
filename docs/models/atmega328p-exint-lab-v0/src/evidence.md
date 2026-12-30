# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads and the interrupts that it asks for.

| What | Where | What it shows |
| --- | --- | --- |
| 23 predicted steps in 4 files, each replayed by a test | `profiles/atmega328p-exint-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 54 checks, two for each rule | `crates/semulith-board/src/atmega328p_exint/checks.rs` | the model keeps each promise, and a block that breaks it is caught |
| every address among the devices, both ways | `crates/semulith-board/src/atmega328p_exint/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| random histories of the pins, for each way to watch them | `crates/semulith-board/src/atmega328p_exint/tests.rs` | flags worked out from the whole history are the same after every cycle |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
