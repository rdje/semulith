# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads, what an access gives and how long it takes.

| What | Where | What it shows |
| --- | --- | --- |
| 18 predicted steps in 3 files, each replayed by a test | `profiles/rp2350-qmi-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 112 checks, two for each rule | `crates/semulith-board/src/rp2350_qmi/checks.rs` | the model keeps each promise, and an interface that breaks it is caught |
| every address of the block, both ways and in every width | `crates/semulith-board/src/rp2350_qmi/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| random accesses and commands beside a second account of the rules | `crates/semulith-board/src/rp2350_qmi/tests.rs` | what goes over the lines, the select pins, the times and the queues are the same |
| the model of a flash memory on the lines | the same file | six read commands, and a sector that is erased and written |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
