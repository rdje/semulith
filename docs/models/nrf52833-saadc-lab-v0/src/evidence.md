# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads, results in the memory and an interrupt line.

| What | Where | What it shows |
| --- | --- | --- |
| 16 predicted steps in 6 files, each replayed by a test | `profiles/nrf52833-saadc-lab-v0/expectations/` | the model agrees with values derived from the product specification |
| 144 checks, two for each rule | `crates/semulith-board/src/nrf52833_saadc/checks.rs` | the model keeps each promise, and a converter that breaks it is caught |
| every address of the 4 KiB, both ways and in every width | `crates/semulith-board/src/nrf52833_saadc/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| forty thousand random steps beside a second account of the rules | `crates/semulith-board/src/nrf52833_saadc/tests.rs` | registers, events and results are the same after each step |

`cargo test -p semulith-board` runs them all.

Programs that use it on the whole chip are in `crates/semulith-board/src/nrf52833/tests/converter.rs`.

**What it does not show:** how a real chip answers. Nothing here was measured on one.
