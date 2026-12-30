# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads, the levels of two outputs and whether the timer wakes the chip.

| What | Where | What it shows |
| --- | --- | --- |
| 23 predicted steps in 3 files, each replayed by a test | `profiles/atmega328p-timer2-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 58 checks, two for each rule | `crates/semulith-board/src/atmega328p_timer2/checks.rs` | the model keeps each promise, and a timer that breaks it is caught |
| every address among the devices, both ways | `crates/semulith-board/src/atmega328p_timer2/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| random programs on the clock of the chip | `crates/semulith-board/src/atmega328p_timer2/tests.rs` | the model of timer 0 |
| random programs on the crystal | the same file | a list of when each store and each flag is due |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
