# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads, the interrupt line and the moment of the event.

| What | Where | What it shows |
| --- | --- | --- |
| 5 predicted steps in 1 files, each replayed by a test | `profiles/nrf52833-temp-lab-v0/expectations/` | the model agrees with values derived from the product specification |
| 58 checks, two for each rule | `crates/semulith-board/src/nrf52833_temp/checks.rs` | the model keeps each promise, and a sensor that breaks it is caught |
| every address of the 4 KiB, both ways and in every width | `crates/semulith-board/src/nrf52833_temp/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| every temperature from -60 °C to 125 °C, in quarters of a degree | `crates/semulith-board/src/nrf52833_temp/tests.rs` | each result, taken as a number with a sign, is the temperature |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
