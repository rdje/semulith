# The method: from product specification to device contract

**1. Read the section, and what holds for the whole chip.** How a task starts and how an event is
kept is not said here but in the section about all devices (§6.1). Such rules are the same for every device of the chip, so their checks are
written once, in `crates/semulith-board/src/nrf52_bus/tests.rs`.

**2. Write down every rule, and every silence.** Of the 29 rules, 13 say that the product specification leaves something open.

**3. Predict from the source alone.** The 9 steps under `expectations/` were derived by hand from the product specification. The numbers
in them are the published first values of the sequence SplitMix64 for the seed 1234567.

**4. Compare the registers.** Nordic publishes a register description for tools, `nrf52833.svd`. A script compared the table of the dossier with
it and with the overview in the product specification. Both agree with it in all 8 registers.

**5. Test each promise both ways.** Each rule has two checks in `crates/semulith-board/src/nrf52833_rng/checks.rs`. The model has to pass an
examination, and a generator that breaks this one rule has to fail the same examination.

**6. Damage the model.** One mistake at a time was planted in it, 41 in all. Each one made a test fail.
