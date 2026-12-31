# The evidence: expectations, then a model

A device runs no instructions, so its evidence is accesses in four windows, register reads and waiting times.

| What | Where | What it shows |
| --- | --- | --- |
| 20 predicted steps in 4 files, each replayed by a test | `profiles/rp2350-xip-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 136 checks, two for each rule | `crates/semulith-board/src/rp2350_xip/checks.rs` | the model keeps each promise, and a cache that breaks it is caught |
| every address of the block, both ways and in every width | `crates/semulith-board/src/rp2350_xip/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| random accesses beside a second account of the rules | `crates/semulith-board/src/rp2350_xip/tests.rs` | words, waiting times, counters, the stream and what reaches the memories are the same after each step |
| the flash interface and the model of a flash memory behind the cache | the same file | what a program reads through all three is what the memory holds |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
