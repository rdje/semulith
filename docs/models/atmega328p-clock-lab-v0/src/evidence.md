# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads, the length of each cycle, what runs in a sleep and how long the chip needs to wake up.

| What | Where | What it shows |
| --- | --- | --- |
| 20 predicted steps in 3 files, each replayed by a test | `profiles/atmega328p-clock-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 90 checks, two for each rule | `crates/semulith-board/src/atmega328p_clock/checks.rs` | the model keeps each promise, and a clock that breaks it is caught |
| every address among the devices, both ways | `crates/semulith-board/src/atmega328p_clock/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| all 256 values of the low fuse byte | `crates/semulith-board/src/atmega328p_clock/tests.rs` | the rows of seven tables of the data sheet |
| each way to sleep with each cause to wake up | the same file | the rows of Table 10-1 |
| random programs | the same file | a list of when each store was made |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
