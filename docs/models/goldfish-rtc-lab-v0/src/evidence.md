# The evidence: expectations, then a model

A device runs no instructions, so its evidence is what its registers read and when its interrupt line rises.

| What | Where | What it shows |
| --- | --- | --- |
| 20 predicted steps in 3 files, each replayed by a test | `profiles/goldfish-rtc-lab-v0/expectations/` | the model agrees with values worked out from the source |
| 58 checks, two for each rule | `crates/semulith-board/src/goldfish/checks.rs` | the model keeps each promise, and a clock that breaks it is caught |
| a random program against a second account of the clock | `crates/semulith-board/src/goldfish/tests.rs` | no order of accesses was found in which the two differ |
| every place of the block, both ways and at every width | the same file | the model has its registers where `registers.sexp` says |

`cargo test -p semulith-board` runs them all.

**What it does not show:** that QEMU behaves the same. That needs a program that runs on both.
