# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads and the signals of pins.

| What | Where | What it shows |
| --- | --- | --- |
| 69 predicted steps in 3 files, each replayed by a test | `profiles/rp2350-io-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 64 checks, two for each rule | `crates/semulith-board/src/rp2350_io/checks.rs` | the model keeps each promise, and a bank that breaks it is caught |
| every address of the block, both ways and in every width | `crates/semulith-board/src/rp2350_io/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| the function of every pin for every number | `crates/semulith-board/src/rp2350_io/tests.rs` | the model has the 56 rows of the two tables, and nothing in their empty cells |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
