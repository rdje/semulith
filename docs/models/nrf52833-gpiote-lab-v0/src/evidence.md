# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads, the level that a channel gives and the interrupt line.

| What | Where | What it shows |
| --- | --- | --- |
| 12 predicted steps in 2 files, each replayed by a test | `profiles/nrf52833-gpiote-lab-v0/expectations/` | the model agrees with values derived from the product specification |
| 68 checks, two for each rule | `crates/semulith-board/src/nrf52833_gpiote/checks.rs` | the model keeps each promise, and a device for the tasks and events of pins that breaks it is caught |
| every address of the 4 KiB, both ways and in every width | `crates/semulith-board/src/nrf52833_gpiote/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| twenty thousand random steps beside a second account of the rules | `crates/semulith-board/src/nrf52833_gpiote/tests.rs` | events, levels and interrupt are the same after each step |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
