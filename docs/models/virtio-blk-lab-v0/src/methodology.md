# The method: from specification to device contract

**1. Read the parts that matter, whole.** The specification covers many devices and three ways to reach them. A disk behind registers in memory
needs eight sections, and those were read from beginning to end. The table of registers was read from the page itself, because the text taken out
of the file mixes up its columns.

**2. Write down every rule, and every silence.** Thirty-six rules are what the text states, and twenty-one say that it leaves something open. Many of the
silences are things that a driver must not do. The text says so and stops there, and a model still has to do something.

**3. Predict before building.** The 26 steps under `expectations/` were derived before the model existed.

**4. Ask what has to be remembered.** The registers do not show which writes are not yet stable, how far the device is in the queue, or whether it was
notified. The model holds these three beside them.

**5. Test each promise both ways.** Each of the 58 rules has two checks in `crates/semulith-board/src/virtio_blk/checks.rs`. The model has to
pass an examination, and a disk that breaks this one rule has to fail the same examination.

**6. Compare with a second account.** A test sends 20,000 random requests, each cut into random pieces at random places, with resets and losses
of power between them. Beside the model it keeps two plain copies of the disk and works out what the whole memory has to look like after each
request. Then it compares every byte.

**7. Send nonsense.** Another test fills the queue with descriptors that make no sense, 20,000 times. The device has to stop and say so, or carry
out what happens to be a request, and a reset has to bring it back.

**8. Damage the model.** One mistake at a time was planted in it, 93 in all. Each one made a test fail.
