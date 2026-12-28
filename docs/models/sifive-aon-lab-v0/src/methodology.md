# The method: from manual to device contract

**1. Read four chapters, and compare them.** The map, the tables of the registers and the text disagree in five places. The dossier lists them.

**2. Write down every rule, and every silence.** Of the 48 rules, 20 say that the manual leaves something open.

**3. Predict from the source alone.** The 28 steps under `expectations/` were derived by hand from the manual: a watchdog that bites, a
carry from one half of a count to the other, and a night of sleep.

**4. Ask what has to be remembered.** Where the power unit is in its program, a request that waits, and two looks at a pin.

**5. Test each promise both ways.** Each rule has two checks in `crates/semulith-board/src/aon/checks.rs`. The model has to pass an
examination, and a block that breaks this one rule has to fail the same examination.

**6. Compare with a second account.** A test keeps a calendar: when the real-time counter was last set, and at which cycle each output of
the power unit will change. It works out their values from the time, and counts the watchdog in plain words.

**7. Damage the model.** One mistake at a time was planted in it, 96 in all. Each one made a test fail.
