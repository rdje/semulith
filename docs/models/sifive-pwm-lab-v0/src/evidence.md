# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads and its outputs, cycle by cycle.

| What | Where | What it shows |
| --- | --- | --- |
| 23 predicted steps in 4 files, each replayed by a test | `profiles/sifive-pwm-lab-v0/expectations/` | the model agrees with values derived from the manual |
| all waveforms of the Figures 11 and 12 | `crates/semulith-board/src/pwm/tests.rs` | the model draws the same |
| 48 checks, two for each rule | `crates/semulith-board/src/pwm/checks.rs` | the model keeps each promise, and a block that breaks it is caught |
| 4,000 random settings over 400 cycles, against an account in plain arithmetic | `crates/semulith-board/src/pwm/tests.rs` | counts, pending bits and outputs agree |
| every place of the block, both ways | the same file | the model answers where `registers.sexp` has a register, and nowhere else |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
