# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads and what goes over its lines.

| What | Where | What it shows |
| --- | --- | --- |
| 19 predicted steps in 4 files, each replayed by a test | `profiles/sifive-spi-lab-v0/expectations/` | the model agrees with values derived from the manual |
| 108 checks, two for each rule | `crates/semulith-board/src/spi/checks.rs` | the model keeps each promise, and a block that breaks it is caught |
| 100,000 random uses, against an account that keeps a calendar of edges | `crates/semulith-board/src/spi/tests.rs` | every frame, every move of a pin and every read agree |
| every place of the block, both ways | the same file | the model answers where `registers.sexp` has a register, and nowhere else |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, a real flash memory, or a chip. No board composes it yet.
