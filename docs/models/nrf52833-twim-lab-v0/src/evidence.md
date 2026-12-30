# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads, the levels of both lines, and the content of the memory.

| What | Where | What it shows |
| --- | --- | --- |
| 31 predicted steps in 3 files, each replayed by a test | `profiles/nrf52833-twim-lab-v0/expectations/` | the model agrees with values derived from the product specification |
| 152 checks, two for each rule | `crates/semulith-board/src/nrf52833_twim/checks.rs` | the model keeps each promise, and a master that breaks it is caught |
| every address of the 4 KiB, both ways and in every width | `crates/semulith-board/src/nrf52833_twim/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| twenty thousand random steps beside a second account of the rules | `crates/semulith-board/src/nrf52833_twim/tests.rs` | registers, both lines and the memory are the same after each step |
| transfers with another device that knows nothing of the master | `crates/semulith-board/src/nrf52833_twim/tests/other.rs` | it hears every byte, and sees no edge that the bus does not allow |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
