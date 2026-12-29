# The evidence: expectations, then a model

A memory runs no instructions, so its evidence is what comes back from its commands and what it holds.

| What | Where | What it shows |
| --- | --- | --- |
| 14 predicted steps in 3 files, each replayed by a test | `profiles/spi-nor-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 78 checks, two for each rule | `crates/semulith-board/src/flash/checks.rs` | the model keeps each promise, and a memory that breaks it is caught |
| tests of each command, of its form and of its time | `crates/semulith-board/src/flash/tests.rs` | the model does what the data sheet says, and nothing in any other form |

`cargo test -p semulith-board` runs them all.

**What it does not show:** that the memory on a HiFive1 Rev B behaves the same. Its data sheet is not here yet.
