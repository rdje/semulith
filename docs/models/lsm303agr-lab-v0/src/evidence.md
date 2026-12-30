# The evidence: expectations, then a model

A sensor runs no instructions, so its evidence is the bytes that it gives on two wires, and the levels of its pins.

| What | Where | What it shows |
| --- | --- | --- |
| 26 predicted steps in 3 files, each replayed by a test | `profiles/lsm303agr-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 170 checks, two for each rule | `crates/semulith-board/src/lsm303agr/checks.rs` | the model keeps each promise, and a sensor that breaks it is caught |
| every register at both addresses, both ways | `crates/semulith-board/src/lsm303agr/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| ten thousand random steps beside a second account of the rules | `crates/semulith-board/src/lsm303agr/tests.rs` | both give the same bytes and the same pins |

`cargo test -p semulith-board` runs them all.

**What it does not show:** how a real sensor differs from its data sheet. No board composes the part yet.
