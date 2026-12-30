# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads, and levels at the pins.

| What | Where | What it shows |
| --- | --- | --- |
| 17 predicted steps in 3 files, each replayed by a test | `profiles/atmega328p-spi-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 70 checks, two for each rule | `crates/semulith-board/src/atmega328p_spi/checks.rs` | the model keeps each promise, and a block that breaks it is caught |
| every address among the devices, both ways | `crates/semulith-board/src/atmega328p_spi/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| two ports that exchange random bytes | `crates/semulith-board/src/atmega328p_spi/tests.rs` | the bytes that the other side was given, and an observer that knows only Figures 19-3 and 19-4 |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
