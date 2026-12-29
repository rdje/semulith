# What the materials do not contain

## Open, and decided here

The sources leave these open or say nothing. The unit has an answer to each, with its reason, in `profile.sexp`. A reading from a real chip could prove an
answer wrong.

- **What `mtval` holds after an illegal instruction.** The architecture allows the instruction or zero. The unit writes the instruction, which helps a
  program more (`D-TVAL`).
- **What a field holds after a value that it cannot hold.** Version 1.10 asks for the same legal value each time, and does not say which. The unit drops one
  of the bits (`D-SETTLED`).
- **Where a handler may stand.** One table of the manual asks for 64 bytes, and its text only when there is a table of handlers. Programs that were built for
  boards with this chip stand on the text, and so does the unit (`D-TRAP-VECTOR`).
- **`wfi` in user mode.** It is illegal here (`D-WFI`).
- **The numbers of the maker and the core.** They read zero, which means that nothing is said (`D-IDENTITY-ZERO`).
- **The right to write a region without the right to read it.** Later versions reserve it. Version 1.10 has it and does not say whether every processor must. The
  unit drops the right to write (`D-PMP`).
- **What waits first ends a `wfi`.** The chip's manual says that a pending interrupt does. The unit asks that it is enabled as well, as version 1.10 advises (`D-WFI`).

## Known to differ from the chip

- **The event counters do not count.** They keep what a program writes to them. On the chip they count the events that a program selects.
- **There is no debugger.** The chip gives a program the registers for hardware breakpoints, and here an access to one is an illegal instruction.
- **One step is one cycle.** On the chip an instruction takes the time that the pipeline, the flash memory and its cache need. A program that measures time in
  cycles gets another answer here.

## Not this unit's

- **The memories, the timer, the interrupt controller and the devices.** They belong to the chip. This also decides where an atomic works: the chip's own memory
  refuses `lr.w` and `sc.w` and takes the other atomics. The processor asks for each in a way that its surroundings can tell apart, and does what they answer.
- **The address of the first instruction.** The chip has a small memory in which it starts.

## Two manuals that differ

SiFive's own manual of the core asks for a multiple of 128 bytes for a table of handlers, and the chip's manual for 64. The unit follows the chip's.
