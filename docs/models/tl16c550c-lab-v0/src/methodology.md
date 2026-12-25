# The method: from data sheet to device contract

**1. Pin the source and read the pages.** The sheet is pinned by its digest and issue. Its tables were read as images, because the text
layer moves rows.

**2. Write down every rule, and every silence.** Thirty-two rules are what the sheet states. Fourteen say that it does not state something.

**3. Say each rule once.** One script put each statement into the profile, the requirements and the obligations, since the
three must agree word for word. `RECORD-SCHEMA` refuses a difference.

**4. Predict before building.** The register reads under `expectations/` were derived before the model existed. Writing the model then
found one wrong step: the FIFO file had not selected 8 data bits, and after a reset the part receives 5. The step now selects them, and no
expected value changed.

**5. Let the part keep its own time.** The model gets the cycles of its input clock from the board, and does the rest itself: the baud
generator, each bit that leaves or arrives, the time-out, the delay of the transmitter interrupt. The first version left this to the
board, which said when "a character time" had passed. That was too coarse. A reader who had not written the model compared it with the
sheet, and found five rules that it broke under checks that passed. Two of them a program could see.

**6. Test each promise both ways.** Each of the 46 rules has two checks in `crates/semulith-board/src/tl16c550c/checks.rs`. The model has to
pass an examination, and a port that breaks this one rule has to fail the same examination. Planting defects showed that the
checks' own port had answered reads of IIR in the model's place. Now the model answers for itself. The checks of time count periods: one
that is a period early or late fails.
