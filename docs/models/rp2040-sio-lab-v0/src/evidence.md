# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads.

| What | Where | What it shows |
| --- | --- | --- |
| 22 predicted steps in 2 files, each replayed by a test | `profiles/rp2040-sio-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 120 checks, two for each rule | `crates/semulith-board/src/rp2040_sio/checks.rs` | the model keeps each promise, and block that breaks it is caught |
| every address of the block, both ways and in every width | `crates/semulith-board/src/rp2040_sio/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| nine programs of the data sheet | `crates/semulith-board/src/rp2040_sio/tests.rs` | the 97 numbers that it prints |
| 4,000 divisions | `crates/semulith-board/src/rp2040_sio/tests.rs` | quotient and remainder add up to the dividend, and the remainder is the right one |
| 20,000 random settings of the interpolators | `crates/semulith-board/src/rp2040_sio/tests.rs` | the same results as one bit at a time |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
