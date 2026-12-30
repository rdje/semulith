# The method: from data sheet to device contract

**1. Read the chapters whole.** Four tables have their columns mixed up in the text of the file. They were read from the picture of their page.

**2. Write down every rule, and every silence.** Of the 85 rules, 30 say that the data sheet leaves something open. One of them is
a contradiction: whether the watermark is passed with exactly as many sets as it says.

**3. Predict from the source alone.** The 26 steps under `expectations/` were derived by hand from the data sheet.

**4. Find the scale.** The steps that Table 3 gives are rounded. All twelve of them follow from one rule: the range has 32768 steps, and the
range that is called 16 g is one of 24 g.

**5. Test each promise both ways.** Each rule has two checks in `crates/semulith-board/src/lsm303agr/checks.rs`. The model has to pass an
examination, and a sensor that breaks this one rule has to fail the same examination. Every access goes over the two wires, bit by bit.

**6. Damage the model.** One mistake at a time was planted in it, 675 in all. Each one made a test fail.
