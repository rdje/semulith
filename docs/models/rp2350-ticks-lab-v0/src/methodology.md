# The method: from data sheet to device contract

**1. Read the section, and what holds for the whole chip.** How a register is written bit by bit is not said here but in the chapter about the
bus. Those rules are the same for every block of the chip and for the RP2040, so their checks are written once, in
`crates/semulith-board/src/rp2040_bus/tests.rs`.

**2. Write down every rule, and every silence.** Of the 20 rules, 9 say that the data sheet leaves something open.

**3. Predict from the source alone.** The 13 steps under `expectations/` were derived by hand from the data sheet. A second
account of the rules, in which a tick comes at each multiple of the length, ran beside the model for 20,000 random steps.

**4. Compare with a second account.** The maker publishes the chip's registers as data. Names, offsets, reset values and the bits that can be
written were compared with it.

**5. Test each promise both ways.** Each rule has two checks in `crates/semulith-board/src/rp2350_ticks/checks.rs`. The model has to pass an
examination, and a block that breaks this one rule has to fail the same examination.

**6. Damage the model.** One mistake at a time was planted in it, 37 in all. Each one made a test fail.
