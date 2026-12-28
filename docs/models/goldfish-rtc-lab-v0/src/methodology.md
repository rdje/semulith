# The method: from code to device contract

**1. Say what kind of source it is.** The other devices of the project follow a manual. This one follows the code of an emulator, so every record
gives an execution environment as its authority, and not an architecture.

**2. State what the code does, not how.** Each rule is a sentence that a program can test. It names the function that shows it.

**3. Look for what a reset does not touch.** The reset names four fields. The time and the kept half are not among them, so they survive it.
A program that takes a 0 in `TIME_HIGH` for a sign of a reset is wrong, and that is a rule here.

**4. Predict from the source alone.** The 20 steps under `expectations/` were worked out by hand: the time across an overflow, alarms for the
future and for the past, and an alarm under a time that is written.

**5. Take nothing from the computer.** The model has no access to a clock. Whoever composes it says how much time has passed.

**6. Test each promise both ways.** Each rule has two checks in `crates/semulith-board/src/goldfish/checks.rs`. The model has to pass an
examination, and a clock that breaks this one rule has to fail the same examination.

**7. Damage the model.** One mistake at a time was planted in it, 51 in all. Each one made a test fail.
