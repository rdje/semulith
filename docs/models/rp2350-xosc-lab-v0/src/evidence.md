# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads and the moment at which its clock can be used.

| What | Where | What it shows |
| --- | --- | --- |
| 22 predicted steps in 2 files, each replayed by a test | `profiles/rp2350-xosc-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 72 checks, two for each rule | `crates/semulith-board/src/rp2350_xosc/checks.rs` | the model keeps each promise, and an oscillator that breaks it is caught |
| every address of the block, both ways and in every width | `crates/semulith-board/src/rp2350_xosc/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| the same swings one by one and many at once | `crates/semulith-board/src/rp2350_xosc/tests.rs` | it does not matter in which portions time is given to the model |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
