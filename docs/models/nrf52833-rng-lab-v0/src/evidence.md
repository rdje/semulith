# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads, the interrupt line and the moments of the events.

| What | Where | What it shows |
| --- | --- | --- |
| 9 predicted steps in 2 files, each replayed by a test | `profiles/nrf52833-rng-lab-v0/expectations/` | the model agrees with values derived from the product specification |
| 58 checks, two for each rule | `crates/semulith-board/src/nrf52833_rng/checks.rs` | the model keeps each promise, and a generator that breaks it is caught |
| every address of the 4 KiB, both ways and in every width | `crates/semulith-board/src/nrf52833_rng/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| how often each number and each bit comes in 65,536 numbers | `crates/semulith-board/src/nrf52833_rng/tests.rs` | the numbers of the model lean to no side |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
