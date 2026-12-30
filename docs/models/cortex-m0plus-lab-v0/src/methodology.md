# The method: from manual to model

**1. Read from the general to the particular.** Arm's manual of the architecture says what every such processor does, and names what each may choose. The
manual of the Cortex-M0+ makes some of these choices, and the data sheet of the RP2040 the others.

**2. Write the instructions as data.** `definitions/arm/v6m.sexp` has one row for each encoding, with the bits as the manual draws them and what the
instruction does. `scripts/gen_thumb.py` makes a function of each row. The assembler of the crate reads the same rows, so it cannot know an instruction that
the processor does not know.

**3. Write down each choice.** Where the manual says UNKNOWN, UNPREDICTABLE or IMPLEMENTATION DEFINED, the unit has a decision with a reason.

**4. Work out the records before the program runs.** Each guest is a short program. For each of its steps the record names every register, flag and
word of memory that changes, and where the manual says so. A small script adds up addresses, frames and cycles; the values and the reasons were written by
hand. Then the engine ran.

**5. Turn each rule into a pair of checks.** The first is the step of a guest that shows the rule. The second puts the value there that a processor
without the rule would have given, and has to be refused.

**6. Break the surroundings.** What the processor expects of its memory, its lines and its time is a promise in the other direction. Six guests run in
surroundings that do not keep one of them, and each notices.

**7. Ask someone else.** Random programs run here and on QEMU, and every register is compared before every instruction.

**What it found.** At the first run the engine and the records differed in four of the 494 steps. In all four the record was wrong and the engine
right. Two did not say that an exception takes a program off the stack of the process, and that the return gives it back, which the manual has in one line
of its pseudocode each. In the two others the Thumb bit was lost one step late. The records were corrected from the manual, and not from the engine.
