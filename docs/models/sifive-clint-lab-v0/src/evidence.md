# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads and the levels it drives.

| What | Where | What it shows |
| --- | --- | --- |
| 14 predicted steps in three files, each replayed by a test | `profiles/sifive-clint-lab-v0/expectations/` | the model agrees with values derived from the sources |
| 36 checks, two for each rule | `crates/semulith-board/src/clint/checks.rs` | the model keeps each promise, and a block that breaks it is caught |
| two further tests | `crates/semulith-board/src/clint/tests.rs` | a periodic timer keeps its period; every offset of the block answers or is refused as declared |
| the firmware probe `timer` | `profiles/virtboard-lab-v0/probes/` | a program on the board sets a time, sleeps, and is interrupted at the right step |

`cargo test -p semulith-board` runs the first three, and [the board's probes](../../virtboard-lab-v0/src/the-probes.md) are the fourth.

**What it does not show:** how long anything takes on hardware. A tick is one step of the hart, by the board's decision.
