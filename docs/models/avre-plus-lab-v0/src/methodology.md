# The method: from manual to model

**1. Read both manuals.** The instruction set manual says what each instruction does in every version of the core. The data sheet of the chip says which
version this is, how large its memories are, and how an interrupt begins.

**2. Write the instructions as data.** `definitions/avr/avre-plus.sexp` has one row for each encoding, with the bits as the manual prints them, what the
instruction does, and the manual's own formula for each flag. `scripts/gen_avr.py` makes a function of each row. The assembler of the crate reads the
same rows, so it cannot know an instruction that the processor does not know.

**3. Write down each choice.** Where a manual calls a result undefined or says nothing, the unit has a decision with a reason.

**4. Work out the records before the program runs.** Each guest is a short program. For each of its steps the record names every register, flag, byte and
word that changes, the cycles, and the cycle in which the data was reached. A small script adds up addresses and cycles, and asks at each step whether
an interrupt has to begin; the values and the reasons were written by hand. Then the engine ran.

**5. Turn each rule into a pair of checks.** The first is the step of a guest that shows the rule. The second puts the value there that a processor
without the rule would have given, and has to be refused.

**6. Break the surroundings.** What the processor expects of its memories and its devices is a promise in the other direction. In 8 runs the
surroundings do not keep one of them, and each time a guest notices.

**7. Ask someone else.** Random programs run here and on QEMU, and every register is compared before every instruction.

**What it found.** At the first run the engine and the records agreed in all 373 steps. That says less than it seems to: the engine had been compared
with QEMU and with hand-made tests before, and the same person read the manual for both.
