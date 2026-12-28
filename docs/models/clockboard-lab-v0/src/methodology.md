# The method: one new part, and a board from a description

**1. Start from a consumer.** archogen generates operating systems, and asked for a board with the clock that its first machine has, QEMU's `goldfish_rtc`. It said
what it wanted to be sure of: that both halves of the time are read as they belong together, and that an interrupt is given back in the right order.

**2. Describe the part first.** The [clock](../../goldfish-rtc-lab-v0/src/introduction.md) became a unit of its own, from QEMU's source, with its rules, its
expectations and its model. Six points stayed open there, and each is a question to a board.

**3. Answer them.** The date at power-on, how fine the time is, how late an alarm rings: `D-CLOCK-DATE` and two more decisions say it. `BOARD-VERDICT` checks that
no point has been forgotten.

**4. Teach the machine the part, once.** The machine that runs any described board, `crates/semulith-board/src/assembled.rs`, had no clock of the day. It has one
now, for every board that will want it. The clock goes with the steps of the hart. Where a step is no whole number of nanoseconds, as on a board at 32,768 Hz times
1,024, the rest is kept and nothing is lost.

**5. Choose the date so that a mistake shows.** The low half of the time runs over every 4.3 seconds, which is 43 million steps. A test that starts anywhere would have to be long
to meet it. A search over the whole seconds of one day found one that lies 4 milliseconds before.

**6. Hold the machine to the numbers.** Each number of the dossier has a test that states it again, and faults that were planted in the machine on purpose show that
the tests notice.

**What it found.** The command made a new machine for each restart, with the disk of the old one and nothing else. A clock would have gone back to the date of
the start. Now the board itself says what a reset leaves. And the command took a program that waits for an alarm for one that waits for nothing.
