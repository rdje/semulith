# What the materials do not contain

## Missing here

The chip has these parts and the model does not. A program that uses one of their registers gets an illegal instruction, so it stops at that place and does
not go wrong in silence (`D-NOT-YET`).

- **The core's own interrupt controller**, which the data sheet calls Xh3irq: 52 lines with priorities, and the registers `meiea` to `meicontext`. The three
  standard interrupts work.
- **Power management**: the register `msleep`. The two instructions `h3.block` and `h3.unblock` do nothing here.
- **`pmpcfgm0`**, with which a region binds machine mode without a lock.
- **Breakpoints and the debugger.**

One step is one cycle. On the chip an instruction takes the time that the pipeline and the memories need, so a program that measures time in cycles gets
another answer here.

## Where the data sheet does not agree with itself

Each has an answer in `profile.sexp`, with its reason. A reading from a real chip could prove one wrong.

- **Bit 1 of `mepc`.** Its table calls the bit reserved. But the core runs instructions of two bytes, and without the bit a program could not go on after an
  interrupt at half of all addresses. The model keeps it (`D-MEPC-BIT-1`).
- **Regions of four bytes.** The table names the mode, and the text says that no region is smaller than 32 bytes. The model turns such a region off
  (`D-NO-NA4`).
- **Two bits of `mip`.** The table calls them writable. The text connects them to the chip's timer and to a register outside the core. A write changes neither
  here (`D-MIP-READ-ONLY`).

## Open, and decided here

- **What a region may allow.** The data sheet forbids no set of rights. The architecture reserves the right to write without the right to read. The model keeps
  what is written (`D-PMP`).
- **A table of handlers at an address that is no multiple of 64.** The data sheet asks for one and does not say what happens otherwise. The model adds four
  times the number to the address that was written (`D-TRAP-VECTOR`).
- **The registers after a reset.** The data sheet says nothing about the integer registers. They start at zero here.

## Faults of the chip that the model has

The data sheet lists two mistakes in the processor, and programs for the chip live with them. The model has them as well.

- **RP2350-E6:** in a protected region the bits for reading and for executing have changed places.
- **RP2350-E7:** in user mode an interrupt waits while `MIE` is clear. The architecture lets it come.
