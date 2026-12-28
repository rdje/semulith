# The method: from manual to device contract

**1. Read the chapter, and its figures.** Figure 2 alone shows that the ring's divider comes before the PLL and that the last divider also acts
on a PLL that is bypassed.

**2. Write down every rule, and every silence.** Of the 25 rules, 13 say that the manual leaves something open.

**3. Predict from the source alone.** The 12 steps under `expectations/` were derived by hand from the manual.

**4. Ask what has to be remembered.** Nothing but the four registers: what is ready, what has locked and how fast the core runs all follow
from them.

**5. Test each promise both ways.** Each rule has two checks in `crates/semulith-board/src/prci/checks.rs`. The model has to pass an
examination, and a block that breaks this one rule has to fail the same examination.

**6. Compare with a second account.** A test works out the clock of 40,000 random settings in fractions, step by step along Figure 2.

**7. Damage the model.** One mistake at a time was planted in it, 52 in all. Each one made a test fail.
