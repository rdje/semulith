# The method: from data sheet to device contract

**1. Read the section, and what holds for the whole chip.** How a register is written bit by bit is not said here but in the chapter about the
bus. Those rules are the same for every block of the chip and for the RP2040, so their checks are written once, in
`crates/semulith-board/src/rp2040_bus/tests.rs`.

**2. Write down every rule, and every silence.** Of the 36 rules, 14 say that the data sheet leaves something open.

**3. Predict from the source alone.** The 22 steps under `expectations/` were derived by hand from the data sheet. The first
file is the start as the maker's library does it, which the data sheet prints.

**4. Compare with a second account.** The maker publishes the chip's registers as data. Names, offsets, the bits that can be written and the reset
values were compared with it. Three reset values differ: that account has 0 for `CTRL`, `DORMANT` and `STARTUP`, and the data sheet says what they
hold. The model follows the data sheet.

**5. Test each promise both ways.** Each rule has two checks in `crates/semulith-board/src/rp2350_xosc/checks.rs`. The model has to pass an
examination, and an oscillator that breaks this one rule has to fail the same examination.

**6. Damage the model.** One mistake at a time was planted in it, 84 in all. Each one made a test fail.
