# The method: from manual to model

**1. Read from the general to the particular.** Arm's manual of the architecture says what every such processor does, and names what each may choose. The
manual of the Cortex-M4 makes some of these choices, and the specification of the nRF52833 the others.

**2. Write the instructions as data.** `definitions/arm/v7m/` has one row for each encoding, with the bits as the manual draws them and what the
instruction does. `scripts/gen_thumb2.py` makes a function of each row. The assembler of the crate reads the same rows, so it cannot know an instruction that
the processor does not know.

**3. Write down each choice.** Where the manual says UNKNOWN, UNPREDICTABLE or IMPLEMENTATION DEFINED, the unit has a decision with a reason.

**4. Work out the records before the program runs.** Each guest is a short program. For each of its steps the record names every register, flag and
word of memory that changes, and where the manual says so. A small script adds up addresses, frames and cycles; the values and the reasons were written by
hand. Then the engine ran.

**5. Turn each rule into a pair of checks.** The first is the step of a guest that shows the rule. The second puts the value there that a processor
without the rule would have given, and has to be refused.

**6. Break the surroundings.** What the processor expects of its memory, its lines and its time is a promise in the other direction. Six guests run in
surroundings that do not keep one of them, and each notices.

**7. Ask someone else.** Random programs run here and on QEMU, and every register is compared before every instruction. LLVM's assembler gives the same
encodings for about 176,000 texts.

**What it found.** Where the engine and a record differed, the record was wrong each time and not the engine. Four kinds of mistake were found: a load or
store that is not aligned costs one or two cycles more; a guest saved a register before it had given it a value; a return that brings back the
floating-point registers takes longer; and a handler that follows another one directly gets the return value of the first. The records were corrected from
the manuals, and not from the engine.
