# The method: from data sheet to device contract

**1. Read the section, and what holds for the whole chip.** How a register is written bit by bit is not said here but in the chapter about the
bus. Those rules are the same for every block of the chip, so their checks are written once, in `crates/semulith-board/src/rp2040_bus/tests.rs`.

**2. Write down every rule, and every silence.** Of the 30 rules, 9 say that the data sheet leaves something open.

**3. Predict from the source alone.** The 49 steps under `expectations/` were derived by hand from the data sheet. One file has the two
tables of functions, one a light that a program switches, and one the pin that selects the flash memory.

**4. Compare with a second account.** The maker publishes the chip's registers as data. Names, offsets, the values after a reset and the bits
that can be written agree. The data also names the functions of the 30 pins, and they are those of
the data sheet's table; it names 15 more, in cells that the table leaves empty.

**5. Test each promise both ways.** Each rule has two checks in `crates/semulith-board/src/rp2040_io/checks.rs`. The model has to pass an
examination, and a bank that breaks this one rule has to fail the same examination.

**6. Damage the model.** One mistake at a time was planted in it, 80 in all. Each one made a test fail.
