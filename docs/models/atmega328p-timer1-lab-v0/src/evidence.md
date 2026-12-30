# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads and the levels of two outputs.

| What | Where | What it shows |
| --- | --- | --- |
| 23 predicted steps in 4 files, each replayed by a test | `profiles/atmega328p-timer1-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 104 checks, two for each rule | `crates/semulith-board/src/atmega328p_timer1/checks.rs` | the model keeps each promise, and a timer that breaks it is caught |
| every address among the devices, both ways | `crates/semulith-board/src/atmega328p_timer1/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| whole rounds, in every mode and with every small TOP and compare value | `crates/semulith-board/src/atmega328p_timer1/tests.rs` | the counter, flags and outputs that the sentences of the data sheet give |
| random inputs, with and without the noise canceler | the same file | the edges that a list of all samples has |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
