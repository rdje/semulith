# The method: from manual to device contract

**1. Read the chapter.** Eighteen registers, four delays, two queues, and a second way to work with a flash.

**2. Write down every rule, and every silence.** Of the 54 rules, 20 say that the manual leaves something open.

**3. Predict from the source alone.** The 19 steps under `expectations/` were derived by hand from the manual: the cycle of each edge
from the formula of the clock and the delays, and the number of periods of a command from its parts.

**4. Ask what has to be remembered.** A transfer ends with the settings with which it began. So a model needs two copies of them.

**5. Test each promise both ways.** Each rule has two checks in `crates/semulith-board/src/spi/checks.rs`. The model has to pass an
examination, and a block that breaks this one rule has to fail the same examination.

**6. Compare with a second account.** A test writes a calendar of edges, with every frame as a list of bits, and compares what goes over
the lines.

**7. Damage the model.** One mistake at a time was planted in it, 126 in all. Each one made a test fail.
