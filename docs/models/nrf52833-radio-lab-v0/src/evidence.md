# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads, levels in the air and bytes in the memory.

| What | Where | What it shows |
| --- | --- | --- |
| 29 predicted steps in 3 files, each replayed by a test | `profiles/nrf52833-radio-lab-v0/expectations/` | the model agrees with values derived from the product specification |
| 214 checks, two for each rule | `crates/semulith-board/src/nrf52833_radio/checks.rs` | the model keeps each promise, and a radio that breaks it is caught |
| every address of the 4 KiB, both ways and in every width | `crates/semulith-board/src/nrf52833_radio/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| a thousand packets of any format against a second account | `crates/semulith-board/src/nrf52833_radio/tests.rs` | every bit in the air is the same |
| two radios with random programs beside the second account | `crates/semulith-board/src/nrf52833_radio/tests.rs` | registers, events, signals and memory are the same after each of 20,000 steps |

`cargo test -p semulith-board` runs them all.

Programs that use it on the whole chip are in `crates/semulith-board/src/nrf52833/tests/air.rs`.

**What it does not show:** how a real chip answers. Nothing here was measured on one.
