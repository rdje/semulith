# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads and the levels of wires.

| What | Where | What it shows |
| --- | --- | --- |
| 20 predicted steps in 3 files, each replayed by a test | `profiles/rp2350-pads-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 60 checks, two for each rule | `crates/semulith-board/src/rp2350_pads/checks.rs` | the model keeps each promise, and a bank of pads that breaks it is caught |
| every address of the block, both ways and in every width | `crates/semulith-board/src/rp2350_pads/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| every setting of a pad with everything that can drive it | `crates/semulith-board/src/rp2350_pads/tests.rs` | the level is that of the rules, taken one after the other |
| every setting behind a shut latch, with four other settings and five wires | `crates/semulith-board/src/rp2350_pads/tests.rs` | the pad does the same as an open one that got no new setting |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
