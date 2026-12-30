# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads, bytes, and cycles.

| What | Where | What it shows |
| --- | --- | --- |
| 14 predicted steps in 2 files, each replayed by a test | `profiles/atmega328p-eeprom-lab-v0/expectations/` | the model agrees with values derived from the data sheet |
| 74 checks, two for each rule | `crates/semulith-board/src/atmega328p_eeprom/checks.rs` | the model keeps each promise, and a block that breaks it is caught |
| every address among the devices, both ways | `crates/semulith-board/src/atmega328p_eeprom/tests.rs` | the model answers where `registers.sexp` has a register, and nowhere else |
| random programs that read, write and reset | `crates/semulith-board/src/atmega328p_eeprom/tests.rs` | a list of bytes, and the sequence of §8.6.3 told a second time |

`cargo test -p semulith-board` runs them all.

**What it does not show:** a program that uses the block, or a chip. No board composes it yet.
