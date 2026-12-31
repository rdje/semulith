# The evidence: expectations, then a model

A device runs no instructions, so its evidence is reads of its registers and of its memory.

| What | Where | What it shows |
| --- | --- | --- |
| 11 predicted steps in 2 files, each replayed by a test | `profiles/rp2350-bootram-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 40 checks, two for each rule | `crates/semulith-board/src/rp2350_bootram/checks.rs` | the model keeps each promise, and a boot RAM that breaks it is caught |
| every address of the block, both ways and in every width | `crates/semulith-board/src/rp2350_bootram/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| twenty thousand random accesses beside a second account | `crates/semulith-board/src/rp2350_bootram/tests.rs` | the same answers as an array of bytes, a set of bits and a list of free locks |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
