# The method: from specification to device contract

**1. Read the whole text.** It has 18 pages. Each rule of the dossier names the section it comes from.

**2. Write down every rule, and every silence.** Seventeen rules are what the text states, and thirteen say that it leaves something open.

**3. Predict before building.** The 22 steps under `expectations/` were derived before the model existed.

**4. Ask what has to be remembered.** After a claim the pending bit is clear, and the line of the device may still be on. Something has to
keep a second request back, and no register shows it. So the model holds two bits for each source beside the registers: the level of its line,
and whether its gateway waits for a completion.

**5. Test each promise both ways.** Each of the 30 rules has two checks in `crates/semulith-board/src/plic/checks.rs`. The model has to pass
an examination, and a block that breaks this one rule has to fail the same examination.

**6. Compare with a second account.** A test keeps plain tables of 70 sources and works out each answer by looking at them one by one. Then it
uses the model at random, 40,000 times, and compares every claim, every pending bit and every notification.

**7. Damage the model.** One mistake at a time was planted in it, 40 in all. Each one made a test fail.
