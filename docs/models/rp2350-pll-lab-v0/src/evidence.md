# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads and the frequency of its output.

| What | Where | What it shows |
| --- | --- | --- |
| 23 predicted steps in 2 files, each replayed by a test | `profiles/rp2350-pll-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 60 checks, two for each rule | `crates/semulith-board/src/rp2350_pll/checks.rs` | the model keeps each promise, and a PLL that breaks it is caught |
| every address of the block, both ways and in every width | `crates/semulith-board/src/rp2350_pll/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| all 25,600 pairs of a first divider and a factor, with a reference of 12 MHz | `crates/semulith-board/src/rp2350_pll/tests.rs` | a second way of reckoning finds the same settings allowed, and the same frequency |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
