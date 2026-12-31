# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads.

| What | Where | What it shows |
| --- | --- | --- |
| 31 predicted steps in 3 files, each replayed by a test | `profiles/rp2350-sio-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 144 checks, two for each rule | `crates/semulith-board/src/rp2350_sio/checks.rs` | the model keeps each promise, and a block that breaks it is caught |
| every address of the block, both ways and in every width | `crates/semulith-board/src/rp2350_sio/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| nine programs of the data sheet | `crates/semulith-board/src/rp2350_sio/tests.rs` | the 97 numbers that it prints |
| 20,000 random settings of the interpolators | `crates/semulith-board/src/rp2350_sio/tests.rs` | the same results as one bit at a time |
| 20,000 random accesses of both processors from both sides | `crates/semulith-board/src/rp2350_sio/tests.rs` | the same answers as a plain second account of the shared parts |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
