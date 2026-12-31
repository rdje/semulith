# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads and the frequency of its clock.

| What | Where | What it shows |
| --- | --- | --- |
| 16 predicted steps in 2 files, each replayed by a test | `profiles/rp2350-rosc-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 96 checks, two for each rule | `crates/semulith-board/src/rp2350_rosc/checks.rs` | the model keeps each promise, and an oscillator that breaks it is caught |
| every address of the block, both ways and in every width | `crates/semulith-board/src/rp2350_rosc/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| each bit of drive of each stage in each range | `crates/semulith-board/src/rp2350_rosc/tests.rs` | more drive is always faster in the ring, and does nothing outside of it |
| the first 64 random bits | `crates/semulith-board/src/rp2350_rosc/tests.rs` | the sequence is the one that a program of its own reckons |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
