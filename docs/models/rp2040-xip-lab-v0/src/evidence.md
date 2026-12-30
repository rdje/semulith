# The evidence: expectations, then a model

A device runs no instructions, so its evidence is reads in five windows, register reads and waiting times.

| What | Where | What it shows |
| --- | --- | --- |
| 17 predicted steps in 3 files, each replayed by a test | `profiles/rp2040-xip-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 136 checks, two for each rule | `crates/semulith-board/src/rp2040_xip/checks.rs` | the model keeps each promise, and a cache that breaks it is caught |
| every address of the block, both ways and in every width | `crates/semulith-board/src/rp2040_xip/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| random accesses beside a second account of the rules | `crates/semulith-board/src/rp2040_xip/tests.rs` | words, waiting times, counters and the stream are the same after each step |
| the interface and the model of a flash memory behind the cache | the same file | what a program reads through all three is what the memory holds |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
