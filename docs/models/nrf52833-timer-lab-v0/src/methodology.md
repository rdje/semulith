# The method: from product specification to device contract

**1. Read the section, and what holds for the whole chip.** How a task starts and how an event is
kept is not said here but in the section about all devices (§6.1). Such rules are the same for every device of the chip, so their checks are
written once, in `crates/semulith-board/src/nrf52_bus/tests.rs`.

**2. Write down every rule, and every silence.** Of the 37 rules, 13 say that the product specification leaves something open.

**3. Predict from the source alone.** The 10 steps under `expectations/` were derived by hand from the product specification.

**4. Compare the registers.** Nordic publishes a register description for tools, `nrf52833.svd`. A script compared the table of the dossier with
it and with the overview in the product specification. Both agree with it in all 29 registers.
The description for tools gives six registers for compares to each of the five timers; the product specification says that three of them have four.

**5. Test each promise both ways.** Each rule has two checks in `crates/semulith-board/src/nrf52833_timer/checks.rs`. The model has to pass an
examination, and a timer that breaks this one rule has to fail the same examination.

**6. Damage the model.** One mistake at a time was planted in it, 120 in all. Each one made a test fail.
