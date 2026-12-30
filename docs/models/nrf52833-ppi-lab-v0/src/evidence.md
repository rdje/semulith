# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads and the channels that start their tasks.

| What | Where | What it shows |
| --- | --- | --- |
| 7 predicted steps in 1 files, each replayed by a test | `profiles/nrf52833-ppi-lab-v0/expectations/` | the model agrees with values derived from the product specification |
| 42 checks, two for each rule | `crates/semulith-board/src/nrf52833_ppi/checks.rs` | the model keeps each promise, and an interconnect that breaks it is caught |
| every address of the 4 KiB, both ways and in every width | `crates/semulith-board/src/nrf52833_ppi/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| twenty thousand random steps beside a second account of the rules | `crates/semulith-board/src/nrf52833_ppi/tests.rs` | the same channels start their tasks after each step |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
