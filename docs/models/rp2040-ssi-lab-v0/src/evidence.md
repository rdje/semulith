# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads, frames on the lines and interrupts.

| What | Where | What it shows |
| --- | --- | --- |
| 16 predicted steps in 3 files, each replayed by a test | `profiles/rp2040-ssi-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 164 checks, two for each rule | `crates/semulith-board/src/rp2040_ssi/checks.rs` | the model keeps each promise, and an interface that breaks it is caught |
| every address of the block, both ways and in every width | `crates/semulith-board/src/rp2040_ssi/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| random transfers beside a second account of the rules | `crates/semulith-board/src/rp2040_ssi/tests.rs` | what goes over the lines, what the queues hold and when a transfer ends are the same |
| the model of a flash memory on the lines | the same file | six commands read it, through the queues and through the window; a part of it is erased and written, and read again |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
