# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads.

| What | Where | What it shows |
| --- | --- | --- |
| 3 predicted steps in 1 files, each replayed by a test | `profiles/nrf52833-ficr-lab-v0/expectations/` | the model agrees with values derived from the product specification |
| 42 checks, two for each rule | `crates/semulith-board/src/nrf52833_ficr/checks.rs` | the model keeps each promise, and registers that breaks it is caught |
| every address of the 4 KiB, both ways and in every width | `crates/semulith-board/src/nrf52833_ficr/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| every register of a chip in which all values differ | `crates/semulith-board/src/nrf52833_ficr/tests.rs` | each word is where a table that was written by hand has it |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
