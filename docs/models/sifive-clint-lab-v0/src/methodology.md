# The method: from manual to device contract

**1. Use two sources, each for what it states.** The manual gives the registers and their addresses. The RISC-V text gives the rules of the comparison.
Each rule names its own.

**2. Write down every rule, and every silence.** Twelve rules are what the sources state, and six say that they do not state something.

**3. Predict before building.** The 14 steps under `expectations/` were derived before the model existed.

**4. Keep the state small.** The timer interrupt is a level, not an event: it is pending while `mtime` is greater than or equal to `mtimecmp`. So
nothing has to be remembered, and a handler ends the interrupt by writing a later time.

**5. Hand the processor levels, not calls.** The block shows each hart two levels, and the board passes them on between two steps. That was the one
thing the processor's contract had to learn, in its version 6.

**6. Test each promise both ways.** Each of the 18 rules has two checks in `crates/semulith-board/src/clint/checks.rs`. The model has to pass an
examination, and a block that breaks this one rule has to fail the same examination.
