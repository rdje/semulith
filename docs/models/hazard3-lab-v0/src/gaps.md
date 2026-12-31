# What the materials do not contain

## Missing here

The chip has these parts and the model does not (`D-NOT-YET`).

- **Breakpoints and the debugger.** A program that uses one of their registers gets an illegal instruction, so it stops at that place and does not go wrong in
  silence.
- **`h3.block` and `h3.unblock`**, with which the chip's two cores wait for each other. They do nothing here. A program that waits with them in a loop, as it
  should, goes round the loop instead of sleeping.

`msleep` keeps what is written. It says how deeply the core sleeps, which changes its power and its time to wake, and the model has neither.

The processor by itself counts one cycle for each step, and so does `mcycle`. A board can ask how many cycles an instruction takes on the chip (`semulith_core::pace_hazard3`),
after the table of the data sheet with its branch predictor, and lets so much time pass for everything around the processor. Two things are open there: a signed
division takes 18 cycles, although it may be 19, and `fence` and the processor's own instructions take one, because the table does not have them.

## Where the data sheet does not agree with itself

Each has an answer in `profile.sexp`, with its reason. A reading from a real chip could prove one wrong.

- **Bit 1 of `mepc`.** Its table calls the bit reserved. But the core runs instructions of two bytes, and without the bit a program could not go on after an
  interrupt at half of all addresses. The model keeps it (`D-MEPC-BIT-1`).
- **Regions of four bytes.** The table names the mode, and the text says that no region is smaller than 32 bytes. The model turns such a region off
  (`D-NO-NA4`).
- **Two bits of `mip`.** The table calls them writable. The text connects them to the chip's timer and to a register outside the core. A write changes neither
  here (`D-MIP-READ-ONLY`).
- **What an update without an interrupt does.** If no line is to be served, a write to `meinext` puts 16 into a priority of `meicontext`. The table says
  `ppreempt`, and the text says `preempt`. The model follows the text, because only that keeps every interrupt away (`D-IRQ-NONE`).

## Open, and decided here

- **Which window a clear means.** The write data of an instruction names the window of an array. For an instruction that clears bits, that can be the operand
  or the value after the clear. The model takes the operand, and the maker's own library passes the number there (`D-IRQ-WINDOW`).
- **What a region may allow.** The data sheet forbids no set of rights. The architecture reserves the right to write without the right to read. The model keeps
  what is written (`D-PMP`).
- **A table of handlers at an address that is no multiple of 64.** The data sheet asks for one and does not say what happens otherwise. The model adds four
  times the number to the address that was written (`D-TRAP-VECTOR`).
- **The registers after a reset.** The data sheet says nothing about the integer registers. They start at zero here.

## Faults of the chip that the model has

The data sheet lists two mistakes in the processor, and programs for the chip live with them. The model has them as well.

- **RP2350-E6:** in a protected region the bits for reading and for executing have changed places.
- **RP2350-E7:** in user mode an interrupt waits while `MIE` is clear. The architecture lets it come.
