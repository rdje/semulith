# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads, words of the memory, answers to packets and interrupts.

| What | Where | What it shows |
| --- | --- | --- |
| 23 predicted steps in 3 files, each replayed by a test | `profiles/rp2040-usb-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 188 checks, two for each rule | `crates/semulith-board/src/rp2040_usb/checks.rs` | the model keeps each promise, and a controller that breaks it is caught |
| every address of the block, both ways and in every width | `crates/semulith-board/src/rp2040_usb/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| 60,000 random packets beside a second account of the rules | `crates/semulith-board/src/rp2040_usb/tests.rs` | the answers, the whole memory and five registers are the same after each packet |
| cycles one by one and many at once | the same file | the time that passes in one step or in many leads to the same state |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
