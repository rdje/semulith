# The method: a board without a model of its own

**1. Start from a consumer.** archogen's first systems run on QEMU's `virt` machine. It asked for a board on which what holds only there fails, and
named what it wanted to be sure of.

**2. Take known parts.** Each of the four devices is a unit that had been described, modelled and checked before. So only the wires are new, and a surprise
is the board's or the program's.

**3. Differ where the sources leave a choice.** Memory after a reset, the contexts of the interrupt controller, the delay of a timer's level, the spacing of the
registers: the specifications leave each open, and a board has to answer. This one gives another answer than `virt`, within what is allowed. A program that
fails here has counted on something that nobody promised.

**4. Judge the description before anything runs.** `BOARD-VERDICT` matches the processor's ten assumptions and the 36 points that the devices leave open.
`BOARD-GEN` holds the board to the rules of `systems/board-rules-v0.sexp`, which every board keeps.

**5. Put the machine together.** The generator writes a plan from the description: what answers where, how the devices reach the processor, and
the clocks. One machine, `crates/semulith-board/src/assembled.rs`, runs any such plan.

**6. Let the boards that were written by hand judge that machine.** From the descriptions of the second and the third board it has to do what their own models do.
It does, to the last byte, on every firmware probe, on 960,000 random requests and on a start of Linux.

**7. Hold it to the numbers they do not have.** The boot memory, the gap, the slow clock, the late level, the spacing and the resting source exist on no other
board here. A test for each compares the machine with the dossier, and faults that were planted in the machine on purpose show that the tests
notice.

**What it found.** Our own loader had counted on memory that is zero: it never wrote what a program's file counts as zero, its `.bss`. And the
[manifest](the-export.md) for compatibility checkers had no way to say that memory is not zero, how far apart registers are, or that a source rests.
