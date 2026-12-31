# The method: a third processor on the same engine

**1. Let the data sheet choose, and the specifications define.** Chapter 3.8 of the data sheet lists the extensions with their versions. What each instruction
does is in the RISC-V specifications. What the control registers hold is in the data sheet.

**2. Import the encodings.** The bits come from the same pinned upstream tables as those of the other two processors. The core's own two instructions are in no such
table, and stand in a small one of this project's.

**3. Write the instructions as data.** Six new files in `definitions/riscv/` hold bit manipulation and the short forms. The language of these files got a few
new words for them: counting zeros, spreading bits, and storing or loading a list of registers.

**4. Give the engine a rule only where the chip has one.** Two of them are known faults of the chip. Each is a constant of this processor, and the other two
keep theirs.

**5. Read the documents a second time.** `scripts/derive_hazard3_expectations.py` executes a test program by the text alone, with a decoder of its own. It
shares its frame with the one for the E31.

**6. Ask others.** The programs run on Sail and on Spike too. Spike knows all standard instructions of this core. Sail 0.14 does not have the instructions for
lists of registers, and can be set closer to the chip in everything else.

**7. Compare the assembler.** The project's assembler learned the new instructions. 1,441 lines with every register, distance and list gave the same bytes as
LLVM's.

**What it found.** The model asked the memory for the second half of an instruction whose fetch it then refused. The second reading showed it, because it
counts the accesses. And the first list of guests had none that stores a list of registers in user mode at the edge of a protected region, which the table of
concerns showed as an empty place. There is one now, `mix-lists`.

**8. Add the interrupt controller.** No RISC-V specification has it, and no simulator that this project holds. Its rules are in chapter 3.8.6 of the data sheet
alone. A program can force each of its lines, so test programs reach all of it: the windows, the order of the lines, and interrupts that interrupt each other.
The second reading keeps one record for each line where the engine keeps one word for all of them.
