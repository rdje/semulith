# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads, the interrupt line, and what it tells the chip.

| What | Where | What it shows |
| --- | --- | --- |
| 19 predicted steps in 3 files, each replayed by a test | `profiles/nrf52833-power-lab-v0/expectations/` | the model agrees with values derived from the product specification |
| 108 checks, two for each rule | `crates/semulith-board/src/nrf52833_power/checks.rs` | the model keeps each promise, and a power control that breaks it is caught |
| every address of the 4 KiB, both ways and in every width | `crates/semulith-board/src/nrf52833_power/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| twenty thousand random steps beside a second account of the rules | `crates/semulith-board/src/nrf52833_power/tests.rs` | registers, interrupt, resets, the memory and the lock of the flash are the same after each step |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
