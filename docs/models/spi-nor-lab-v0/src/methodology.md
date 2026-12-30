# The method: from data sheet to device contract

**1. Take the source that is there, and say which one is missing.** The unit does not claim to be the part on the board.

**2. Read how a command begins and ends before the commands.** Most rules follow from the select pin: it starts a command, ends it, and
makes a write begin.

**3. Write down every rule, and every silence.** Of the 44 rules, 16 say that the data sheet leaves something open or to the type.

**4. Predict from the source alone.** The 17 steps under `expectations/` were derived by hand: five ways to read, an erased block with a
programmed page, and a reset.

**5. Let writes take their time.** A memory that is ready at once would hide the commonest mistake: a program that does not wait, or that
runs from the memory while it erases it.

**6. Test each promise both ways.** Each rule has two checks in `crates/semulith-board/src/flash/checks.rs`. The model has to pass an
examination, and a memory that breaks this one rule has to fail the same examination.

**7. Damage the model.** One mistake at a time was planted in it, 100 in all. Each one made a test fail.
