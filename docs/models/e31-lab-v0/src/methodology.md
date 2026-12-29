# The method: a second processor on the same engine

**1. Let the chip's manual choose, and the architecture define.** The manual says *RV32IMAC, two modes, eight regions*. The RISC-V specifications say what that
means. Where the manual says more, such as that a table of handlers starts at a multiple of 64, it wins.

**2. Import the encodings.** The bits of each instruction come from the same pinned upstream tables as those of the 64-bit processor. The check of the
import compares the names on both sides, and all 95 are the same.

**3. Write the instructions as data.** `definitions/riscv/rv32*.sem.sexp` says for each instruction what it does, in the language that the 64-bit ones use. The
64-bit processor needs a second form of many instructions for numbers of 32 bits, such as `addw`. This one does not have them.

**4. Take the engine as it is.** Before this unit, the engine knew one processor. Now it asks each for its table of instructions, its registers and its rules,
and has no line for the E31 alone. Linux on the 64-bit processor behaves as before, compared to the last byte over 400 million steps.

**5. Read the specification a second time.** `scripts/derive_e31_expectations.py` executes a test program by the text alone. It has its own decoder, written from
the formats in the specification and not from the tables, and refuses a program if the assembler and that decoder disagree about one instruction.

**6. Ask others.** The programs then run on Sail and on Spike. `profiles/e31-lab-v0/reference/sail-settings.sexp` says in twenty rows how Sail has to be set
up to be this processor, and why.

**7. Let someone else read.** A reader who had not written the unit compared its rules with version 1.10 of the privileged architecture and with both manuals, and
listed what contradicts them.

**What it found.** The unit followed newer rules than its chip in several places. Both readings and both simulators had agreed on them, because all four know later
versions of the architecture; only the reader with the document of 2017 saw it. And no program had an instruction with one half on each side of a protected region's border, which the table of concerns showed as an empty
place. There is one now, `mix-edge`.
