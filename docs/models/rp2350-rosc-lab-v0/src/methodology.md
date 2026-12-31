# The method: from data sheet to device contract

**1. Read the section, and what holds for the whole chip.** How a register is written bit by bit is not said here but in the chapter about the
bus. Those rules are the same for every block of the chip and for the RP2040, so their checks are written once, in
`crates/semulith-board/src/rp2040_bus/tests.rs`.

**2. Write down every rule, and every silence.** Of the 48 rules, 23 say that the data sheet leaves something open.

**3. Predict from the source alone.** The 16 steps under `expectations/` were derived by hand from the data sheet.

**4. Compare with a second account.** The maker publishes the chip's registers as data. Names, offsets and the bits that can be
written agree. Four reset values differ: that account has 0 where the data sheet says what `CTRL`, `DORMANT`, `DIV` and `STATUS` hold once the chip has
started. The model follows the data sheet. Its text for `DIV` also names 256 as the largest divider, where the data sheet has 128.

**5. Test each promise both ways.** Each rule has two checks in `crates/semulith-board/src/rp2350_rosc/checks.rs`. The model has to pass an
examination, and an oscillator that breaks this one rule has to fail the same examination.

**6. Damage the model.** One mistake at a time was planted in it, 114 in all. Each one made a test fail.
