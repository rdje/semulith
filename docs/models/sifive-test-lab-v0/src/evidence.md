# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register accesses and the request they make.

| What | Where | What it shows |
| --- | --- | --- |
| nine predicted writes, replayed by a test | `profiles/sifive-test-lab-v0/expectations/` | the model asks for what the source would |
| 26 checks, two for each rule | `crates/semulith-board/src/finisher/checks.rs` | the model keeps each promise, and a device that breaks it is caught |
| two further tests | `crates/semulith-board/src/finisher/tests.rs` | every one of the 65,536 status values, and every offset of the region |
| the firmware probe `power-off` | `profiles/virtboard-lab-v0/probes/` | a program on the board ends its run, and the run ends with that instruction |

`cargo test -p semulith-board` runs the first three, and [the board's probes](../../virtboard-lab-v0/src/the-probes.md) are the fourth.

**What it does not show:** anything about a real board. None has this device.
