# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads and what the memory holds.

| What | Where | What it shows |
| --- | --- | --- |
| 14 predicted steps in 3 files, each replayed by a test | `profiles/sifive-otp-lab-v0/expectations/` | the model agrees with values derived from the manual |
| 56 checks, two for each rule | `crates/semulith-board/src/otp/checks.rs` | the model keeps each promise, and a block that breaks it is caught |
| 60,000 random uses, against an account that reads the procedure from a diary | `crates/semulith-board/src/otp/tests.rs` | the same bits are programmed, and every read agrees |
| every place of the block, both ways | the same file | the model answers where `registers.sexp` has a register, and nowhere else |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that programs the memory, or a chip. No board composes the block yet.
