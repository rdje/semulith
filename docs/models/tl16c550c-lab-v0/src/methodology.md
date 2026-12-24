# The method: from data sheet to device contract

**1. Pin the source and read the pages.** The sheet is pinned by its digest and issue. Its tables were read as images, because the text
layer moves rows.

**2. Write down every rule, and every silence.** Thirty rules are what the sheet states. Sixteen say that it does not state something.

**3. Say each rule once.** One script put each statement into the profile, the requirements and the obligations, since the
three must agree word for word. `RECORD-SCHEMA` refuses a difference.

**4. Predict before building.** The register reads under `expectations/` were derived before the model existed. Writing the model then
found one wrong step: the FIFO file had not selected 8 data bits, and after a reset the part receives 5. The step now selects them, and no
expected value changed.

**5. Leave time to the board.** The model has no clock. The board says when a character time has passed, so the serial port and the
timer share one measure of time. A port that moves characters only when it is polled, as on the first board, would not do:
a program that sleeps until an interrupt never polls.

**6. Test each promise both ways.** Each of the 46 rules has two checks in `crates/semulith-board/src/tl16c550c/checks.rs`. The model has to
pass an examination, and a port that breaks this one rule has to fail the same examination. Planting defects showed that the
checks' own port had answered reads of IIR in the model's place. Now the model answers for itself.
