# The method: from data sheet to device contract

**1. Read the section, and what holds for the whole chip.** How a register is written bit by bit is not said here but in the chapter about the
bus. Those rules are the same for every block of the chip, so their checks are written once, in `crates/semulith-board/src/rp2040_bus/tests.rs`.

**2. Write down every rule, and every silence.** Of the 51 rules, 24 say that the data sheet leaves something open.

**3. Predict from the source alone.** The 24 steps under `expectations/` were derived by hand from the data sheet. They are the clocks that the maker's
library sets, a revival, and four measurements.

**4. Compare with a second account.** The maker publishes the chip's registers as data. Names, offsets and the bits that can be
written agree. Two reset values differ: `ENABLED0` and `ENABLED1` have 0 in both accounts, although every clock is enabled after a reset. The model
follows the text.

**5. Test each promise both ways.** Each rule has two checks in `crates/semulith-board/src/rp2040_clocks/checks.rs`. The model has to pass an
examination, and clock generators that breaks this one rule has to fail the same examination.

**6. Damage the model.** One mistake at a time was planted in it, 145 in all. Each one made a test fail.
