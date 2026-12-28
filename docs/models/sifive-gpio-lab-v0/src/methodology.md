# The method: from manual to device contract

**1. Read the chapter, and the circuit.** Figure 9 shows one pin with all its registers. Four rules are in no sentence of the text.

**2. Write down every rule, and every silence.** Of the 25 rules, 7 say that the manual leaves something open.

**3. Predict from the source alone.** The 18 steps under `expectations/` were derived by hand from the manual: a light, a button, and
lights that belong to a device of the chip.

**4. Ask what has to be remembered.** The value of each pin as it was. A rise is a difference between two values.

**5. Test each promise both ways.** Each rule has two checks in `crates/semulith-board/src/gpio/checks.rs`. The model has to pass an
examination, and a block that breaks this one rule has to fail the same examination.

**6. Compare with a second account.** A test draws the circuit of Figure 9 for a single pin, gate by gate, and compares all 32 pins over
random uses.

**7. Damage the model.** One mistake at a time was planted in it, 56 in all. Each one made a test fail.
