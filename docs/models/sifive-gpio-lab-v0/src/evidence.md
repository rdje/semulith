# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads, the levels at the pins, and the interrupts.

| What | Where | What it shows |
| --- | --- | --- |
| 18 predicted steps in 3 files, each replayed by a test | `profiles/sifive-gpio-lab-v0/expectations/` | the model agrees with values derived from the manual |
| 50 checks, two for each rule | `crates/semulith-board/src/gpio/checks.rs` | the model keeps each promise, and a block that breaks it is caught |
| 40,000 random uses, against the circuit of one pin | `crates/semulith-board/src/gpio/tests.rs` | registers, pins and interrupts agree at all 32 pins |
| every place of the block, both ways | the same file | the model answers where `registers.sexp` has a register, and nowhere else |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the pins, or a chip. No board composes the block yet.
