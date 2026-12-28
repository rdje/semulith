# The method: from manual to device contract

**1. Read the chapter, and look for its other half.** The controller is described. The memory behind it has a data sheet of its own, and
the manual does not name it.

**2. Write down every rule, and every silence.** Of the 28 rules, 17 say that the manual leaves something open.

**3. Predict from the source alone.** The 14 steps under `expectations/` were derived by hand from the manual: two bits programmed by the
procedure, the cycles of a read, and a lock that comes too early.

**4. Be strict where nothing is said.** A model that programs a bit after a careless pulse would hide the mistake that destroys a chip.

**5. Test each promise both ways.** Each rule has two checks in `crates/semulith-board/src/otp/checks.rs`. The model has to pass an
examination, and a block that breaks this one rule has to fail the same examination.

**6. Compare with a second account.** A test keeps a diary of what a program has done and reads the procedure from it, step by step, at
every falling edge.

**7. Damage the model.** One mistake at a time was planted in it, 70 in all. Each one made a test fail.
