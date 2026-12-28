# The method: from manual to device contract

**1. Read the chapter, and the circuit.** Figure 10 shows every gate between the count and the pins.

**2. Write down every rule, and every silence.** Of the 24 rules, 7 say that the manual leaves something open.

**3. Predict from the source alone.** The 23 steps under `expectations/` were derived by hand from the manual. Those of the first file
are read from the waveforms that Figure 11 draws.

**4. Ask what has to be remembered.** One flip-flop beside the registers, which the figure has and no table names.

**5. Test each promise both ways.** Each rule has two checks in `crates/semulith-board/src/pwm/checks.rs`. The model has to pass an
examination, and a block that breaks this one rule has to fail the same examination.

**6. Compare with a second account.** A test tells the story of the text, waveform by waveform, in plain arithmetic, and compares it
with the model over random settings.

**7. Damage the model.** One mistake at a time was planted in it, 69 in all. Each one made a test fail.
