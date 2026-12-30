# The method: from data sheet to device contract

**1. Read the section, and what holds for the whole chip.** That SBI and CBI touch one bit alone is not said here but in the
section about all registers (§8.5). Such rules are the same for every device of the chip, so their checks are written once, in `crates/semulith-board/src/atmega328p_bus/tests.rs`.

**2. Write down every rule, and every silence.** Of the 37 rules, 14 say that the data sheet leaves something open.

**3. Predict from the source alone.** The 14 steps under `expectations/` were derived by hand from the data sheet.

**4. Tell the rules a second time.** Random programs run beside a list of 1024 bytes and the
moment at which the last write ends.

**5. Test each promise both ways.** Each rule has two checks in `crates/semulith-board/src/atmega328p_eeprom/checks.rs`. The model has to pass an
examination, and a block that breaks this one rule has to fail the same examination.

**6. Damage the model.** One mistake at a time was planted in it, 104 in all. Each one made a test fail.
