# The method: from data sheet to device contract

**1. Read the section, and what holds for the whole chip.** That SBI and CBI touch one bit alone is not said here but in the
section about all registers (§8.5). Such rules are the same for every device of the chip, so their checks are written once, in `crates/semulith-board/src/atmega328p_bus/tests.rs`.

**2. Write down every rule, and every silence.** Of the 52 rules, 10 say that the data sheet leaves something open.

**3. Predict from the source alone.** The 23 steps under `expectations/` were derived by hand from the data sheet.

**4. Tell the rules a second time.** A test draws whole rounds of the counter for each of the modes, from the
sentences about each, and compares them with the model clock by clock. Another one draws random inputs and looks for their edges in the list of samples.

**5. Test each promise both ways.** Each rule has two checks in `crates/semulith-board/src/atmega328p_timer1/checks.rs`. The model has to pass an
examination, and a timer that breaks this one rule has to fail the same examination.

**6. Damage the model.** One mistake at a time was planted in it, 239 in all. Each one made a test fail.
