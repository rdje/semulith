# The evidence: expectations, then a model

A device runs no instructions, so its evidence is what it leaves in its registers and in the machine's memory, and what it puts on the wire.

| What | Where | What it shows |
| --- | --- | --- |
| 17 predicted steps in three files, each replayed by a test | `profiles/virtio-net-lab-v0/expectations/` | the model agrees with values derived from the specification |
| 118 checks, two for each rule | `crates/semulith-board/src/virtio_net/checks.rs` | the model keeps each promise, and a card that breaks it is caught |
| a random comparison with a plain second account | `crates/semulith-board/src/virtio_net/tests.rs` | 20,000 moves in both directions, every packet compared whole |
| a driver that knows only the specification's numbers | the same file | no register or feature has a wrong number behind a right name |
| two queues full of nonsense | the same file | the device stops or goes on, and never fails itself |
| five further tests | the same file | among them: the indexes go round, a packet or a full ring fits the queue, a copy of the machine goes on alike |

`cargo test -p semulith-board` runs them all.

**What it does not show:** an operating system's driver. The tests of `computer-lab-v0` use the card on that board, and no
program of its own does yet.
