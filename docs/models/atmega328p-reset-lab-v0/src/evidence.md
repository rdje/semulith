# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads, whether the chip is held, and what the watchdog does.

| What | Where | What it shows |
| --- | --- | --- |
| 21 predicted steps in 3 files, each replayed by a test | `profiles/atmega328p-reset-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 72 checks, two for each rule | `crates/semulith-board/src/atmega328p_reset/checks.rs` | the model keeps each promise, and a block that breaks it is caught |
| every address among the devices, both ways | `crates/semulith-board/src/atmega328p_reset/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| random stores, times and interrupts | `crates/semulith-board/src/atmega328p_reset/tests.rs` | Table 11-1, told a second time as a list of cases |
| random supplies and levels at the pin | the same file | the flags that follow from the last level on each side |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
