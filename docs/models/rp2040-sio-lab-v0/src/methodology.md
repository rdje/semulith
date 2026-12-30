# The method: from data sheet to device contract

**1. Read the section, and what holds for the whole chip.** What a narrow access does is not said here but in the chapter about the bus, and
what the types in the tables mean in an appendix. Those rules are the same for every block of the chip, so their checks are written once, in `crates/semulith-board/src/rp2040_bus/tests.rs`.

**2. Write down every rule, and every silence.** Of the 60 rules, 15 say that the data sheet leaves something open.

**3. Predict from the source alone.** The 22 steps under `expectations/` come from the data sheet. Twelve show two processors at
work and were derived by hand. The other nine are programs for the interpolators, and the data sheet itself prints what they give: 97 numbers.

**4. Compare with a second account.** The maker publishes the chip's registers as data. Names, offsets, the values after a reset and the bits
that can be written agree.

**5. Test each promise both ways.** Each rule has two checks in `crates/semulith-board/src/rp2040_sio/checks.rs`. The model has to pass an
examination, and block that breaks this one rule has to fail the same examination.

**6. Damage the model.** One mistake at a time was planted in it, 148 in all. Each one made a test fail.
