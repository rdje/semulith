# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads, and levels of the wires.

| What | Where | What it shows |
| --- | --- | --- |
| 31 predicted steps in 4 files, each replayed by a test | `profiles/atmega328p-twi-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 108 checks, two for each rule | `crates/semulith-board/src/atmega328p_twi/checks.rs` | the model keeps each promise, and a block that breaks it is caught |
| every address among the devices, both ways | `crates/semulith-board/src/atmega328p_twi/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| random transfers with a master and a memory of the tests | `crates/semulith-board/src/atmega328p_twi/tests.rs` | Tables 22-2 to 22-6 as lists, and what is seen on the wires |
| several models on one bus | the same file | every byte that one has sent, another one has received |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
