# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads, levels of pins and bytes in the memory.

| What | Where | What it shows |
| --- | --- | --- |
| 27 predicted steps in 3 files, each replayed by a test | `profiles/nrf52833-spim-lab-v0/expectations/` | the model agrees with values derived from the product specification |
| 158 checks, two for each rule | `crates/semulith-board/src/nrf52833_spim/checks.rs` | the model keeps each promise, and a master that breaks it is caught |
| every address of the 4 KiB, both ways and in every width | `crates/semulith-board/src/nrf52833_spim/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| thirty thousand random steps beside a second account of the rules | `crates/semulith-board/src/nrf52833_spim/tests.rs` | registers, events, lines and memory are the same after each step |

`cargo test -p semulith-board` runs them all.

Programs that use it on the whole chip are in `crates/semulith-board/src/nrf52833/tests/spi.rs`.

**What it does not show:** how a real chip answers. Nothing here was measured on one.
