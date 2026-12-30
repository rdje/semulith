# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads and the frequencies of clocks.

| What | Where | What it shows |
| --- | --- | --- |
| 24 predicted steps in 3 files, each replayed by a test | `profiles/rp2040-clocks-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 102 checks, two for each rule | `crates/semulith-board/src/rp2040_clocks/checks.rs` | the model keeps each promise, and clock generators that breaks it is caught |
| every address of the block, both ways and in every width | `crates/semulith-board/src/rp2040_clocks/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| the same time in portions of six sizes, with a clock that stops at five moments | `crates/semulith-board/src/rp2040_clocks/tests.rs` | the block ends in the same state each time |
| the time until the next event | `crates/semulith-board/src/rp2040_clocks/tests.rs` | something changes then, and nothing before it |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
