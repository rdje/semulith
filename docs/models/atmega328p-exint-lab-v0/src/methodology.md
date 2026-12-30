# The method: from data sheet to device contract

**1. Read the section, and what holds for the whole chip.** That SBI and CBI touch one bit alone is not said here but in the
section about all registers (§8.5). Such rules are the same for every device of the chip, so their checks are written once, in `crates/semulith-board/src/atmega328p_bus/tests.rs`.

**2. Write down every rule, and every silence.** Of the 27 rules, 6 say that the data sheet leaves something open.

**3. Predict from the source alone.** The 23 steps under `expectations/` were derived by hand from the data sheet. One of the
four files is the data sheet's own timing diagram, edge by edge.

**4. Tell the rules a second time.** A test works out from the whole history of the pins which flags must be set, without stages, and compares
that with the model after every cycle.

**5. Test each promise both ways.** Each rule has two checks in `crates/semulith-board/src/atmega328p_exint/checks.rs`. The model has to pass an
examination, and a block that breaks this one rule has to fail the same examination.

**6. Damage the model.** One mistake at a time was planted in it, 75 in all. Each one made a test fail.
