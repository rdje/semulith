# The method: from data sheet to device contract

**1. Read the section, and what holds for the whole chip.** That SBI and CBI touch one bit alone is not said here but in the
section about all registers (§8.5). Such rules are the same for every device of the chip, so their checks are written once, in `crates/semulith-board/src/atmega328p_bus/tests.rs`.

**2. Write down every rule, and every silence.** Of the 36 rules, 10 say that the data sheet leaves something open.

**3. Predict from the source alone.** The 21 steps under `expectations/` were derived by hand from the data sheet.

**4. Tell the rules a second time.** Random programs run beside a list of the times at which the watchdog was restarted, and random supplies
beside the two levels, which are worked out anew at every step.

**5. Test each promise both ways.** Each rule has two checks in `crates/semulith-board/src/atmega328p_reset/checks.rs`. The model has to pass an
examination, and a block that breaks this one rule has to fail the same examination.

**6. Damage the model.** One mistake at a time was planted in it, 161 in all. Each one made a test fail.
