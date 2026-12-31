# The method: from data sheet to device contract

**1. Read the section, and what holds for the whole chip.** How a register is written bit by bit is not said here but in the chapter about the
bus. Those rules are the same for every block of the chip and for the RP2040, so their checks are written once, in
`crates/semulith-board/src/rp2040_bus/tests.rs`.

**2. Write down every rule, and every silence.** Of the 32 rules, 10 say that the data sheet leaves something open.

**3. Predict from the source alone.** The 69 steps under `expectations/` were derived by hand from the data sheet. One file has the two
tables of functions, one a light that a program switches, and one the pin that selects the flash memory.

**4. Compare with a second account.** The maker publishes the chip's registers as data. Names, offsets, the values after a reset and the bits
that can be written agree. Six summaries have another name in the data: the data sheet says `COMA_WAKE`, and it `DORMANT_WAKE`. The
data also names the functions of all 56 pins, and they are those of the two tables; it names four more, a debug port.

**5. Test each promise both ways.** Each rule has two checks in `crates/semulith-board/src/rp2350_io/checks.rs`. The model has to pass an
examination, and a bank that breaks this one rule has to fail the same examination.

**6. Damage the model.** One mistake at a time was planted in it, 94 in all. Each one made a test fail.
