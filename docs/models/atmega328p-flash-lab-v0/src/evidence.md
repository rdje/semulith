# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads, and words of the memory.

| What | Where | What it shows |
| --- | --- | --- |
| 16 predicted steps in 3 files, each replayed by a test | `profiles/atmega328p-flash-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 80 checks, two for each rule | `crates/semulith-board/src/atmega328p_flash/checks.rs` | the model keeps each promise, and a block that breaks it is caught |
| every address among the devices, both ways | `crates/semulith-board/src/atmega328p_flash/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| random commands, times, sections and lock bits | `crates/semulith-board/src/atmega328p_flash/tests.rs` | a list of all words, and times worked out as numbers of cycles |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
