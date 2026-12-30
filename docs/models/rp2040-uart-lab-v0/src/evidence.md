# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads, levels and interrupts.

| What | Where | What it shows |
| --- | --- | --- |
| 26 predicted steps in 3 files, each replayed by a test | `profiles/rp2040-uart-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 158 checks, two for each rule | `crates/semulith-board/src/rp2040_uart/checks.rs` | the model keeps each promise, and a port that breaks it is caught |
| every address of the block, both ways and in every width | `crates/semulith-board/src/rp2040_uart/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| half a million random pulses beside a second account of the rules | `crates/semulith-board/src/rp2040_uart/tests.rs` | flags, interrupts, pins and requests are the same after each pulse |
| a far end that knows only the wire | the same file | it reads every format, and is understood in every format, also at a speed that is 3 % off |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
