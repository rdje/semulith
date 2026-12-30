# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads, the content of the memory, and what becomes of a store.

| What | Where | What it shows |
| --- | --- | --- |
| 14 predicted steps in 3 files, each replayed by a test | `profiles/nrf52833-nvmc-lab-v0/expectations/` | the model agrees with values derived from the product specification |
| 98 checks, two for each rule | `crates/semulith-board/src/nrf52833_nvmc/checks.rs` | the model keeps each promise, and a controller that breaks it is caught |
| every address of the 4 KiB, both ways and in every width | `crates/semulith-board/src/nrf52833_nvmc/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| twenty thousand random steps beside a second account of the rules | `crates/semulith-board/src/nrf52833_nvmc/tests.rs` | registers, memory, stores and the cache are the same after each step |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
