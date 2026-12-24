# The evidence: expectations, then a model

A device runs no instructions, so its evidence is register reads. The dossier declares it: `(comparison register-expectations)`.

| What | Where | What it shows |
| --- | --- | --- |
| 14 predicted steps in four files, each replayed by a test | `profiles/tl16c550c-lab-v0/expectations/` | the model's reads agree with values derived from the sheet |
| 92 checks, two for each rule | `crates/semulith-board/src/tl16c550c/checks.rs` | the model keeps each promise, and a port that breaks it is caught |
| two further tests | `crates/semulith-board/src/tl16c550c/tests.rs` | a driver that works by interrupts echoes a line without a pause; the registers stay consistent under random use |
| two firmware probes | `serial` and `loopback` in `profiles/virtboard-lab-v0/probes/` | a program on the board sees the same, through the processor |

`cargo test -p semulith-board` runs the first three, and [the board's probes](../../virtboard-lab-v0/src/the-probes.md) are the fourth.

**What it does not show:** that a real TL16C550C behaves so where the sheet is silent, or that the reading of the sheet is right
where only one reader made it. No real part and no other model was compared.
