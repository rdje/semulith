# The method: from specification to device contract

**1. Split off what is common.** The disk had a model already, and more than half of it said nothing about disks: the registers, the start-up, the queues.
That part became a module of its own (`crates/semulith-board/src/virtio.rs`), and the disk's tests had to pass on it, with the names of its parts adapted, before the card began.

**2. Read the rest, whole.** Section 5.1 describes the network device. It was read from beginning to end, except for the legacy interface.

**3. Write down every rule, and every silence.** Thirty-four rules are what the text states, and twenty-five say that it leaves something open. Many of the
silences are things that a driver must not do.

**4. Predict.** The 17 steps under `expectations/` were derived from the text and not from the model.

**5. Test each promise both ways.** Each of the 59 rules has two checks in `crates/semulith-board/src/virtio_net/checks.rs`. The model has to
pass an examination, and a card that breaks this one rule has to fail the same examination.

**6. Compare with a second account.** A test makes 20,000 random moves: a packet goes out, cut into random pieces, or one arrives, or the driver
offers a buffer. Beside the model it keeps its own list of what went over the wire, and compares every byte.

**7. Send nonsense.** Another test fills both queues with descriptors that make no sense, 20,000 times. The device has to stop and say so, or carry
out what happens to be a packet, and a reset has to bring it back.

**8. Damage the model.** One mistake at a time was planted in it and in the common part, 60 in all. Each one made a test fail. In the first round two had
not. The tests called every register and feature by the model's own name, so a wrong number behind a name went unnoticed, and nothing asked
whether a packet waits. Now one driver for each device knows only the numbers of the specification, and another test asks.
