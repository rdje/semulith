# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads and the levels at TXD and XCK.

| What | Where | What it shows |
| --- | --- | --- |
| 27 predicted steps in 5 files, each replayed by a test | `profiles/atmega328p-usart-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 96 checks, two for each rule | `crates/semulith-board/src/atmega328p_usart/checks.rs` | the model keeps each promise, and a port that breaks it is caught |
| every address among the devices, both ways | `crates/semulith-board/src/atmega328p_usart/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| random characters in every format, sent | `crates/semulith-board/src/atmega328p_usart/tests.rs` | a drawing of the line, cycle by cycle |
| the same, received | the same file | lines at the limits of Tables 20-2 and 20-3, at every moment within a sample |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
