# The evidence: expectations, then a model

A device runs no instructions, so its evidence is what it leaves in its registers, in the machine's memory and on the disk.

| What | Where | What it shows |
| --- | --- | --- |
| 26 predicted steps in five files, each replayed by a test | `profiles/virtio-blk-lab-v0/expectations/` | the model agrees with values derived from the specification |
| 116 checks, two for each rule | `crates/semulith-board/src/virtio_blk/checks.rs` | the model keeps each promise, and a disk that breaks it is caught |
| a random comparison with a plain second account | `crates/semulith-board/src/virtio_blk/tests.rs` | 20,000 requests, the whole memory compared after each one |
| a queue full of nonsense | the same file | the device stops or goes on, and never fails itself |
| seven further tests | the same file | among them: the indexes go round, a request or a full ring fits the queue, a copy of the machine goes on alike |

`cargo test -p semulith-board` runs them all.

**What it does not show:** an operating system's driver. Small programs use the disk on `computer-lab-v0`, and no
operating system has run there yet.
