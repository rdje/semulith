# MCU-RP2040: the first Arm processor and the first microcontroller with two cores, Raspberry Pi's RP2040, and the Pico board

## Metadata

- Tree ID: `MCU-RP2040`
- Status: `active`
- Roadmap lane: `ROADMAP.md`'s north star: model widely, microcontrollers among it
- Gate: none of its own yet
- Depends on: the rules for boards (`BOARD-COMPOSE`), the shape of a chip as `MCU-FE310.3` built it
- Unlocks: Arm's M-profile, which most microcontrollers speak; a chip with two cores
- Created: `2026-12-30`
- Owner: repo-local workflow

## Goal

The user's word of `2026-12-25`: as many processors, microcontrollers and boards as possible
([`decision_models-and-boards-before-the-console.md`](../decisions/decision_models-and-boards-before-the-console.md)).

Arm's Cortex-M0+ is the smallest processor of the architecture that most microcontrollers have. Its manual describes 86 encodings and a small system
part: exceptions, an interrupt controller, a timer, protection of memory. The RP2040 has two of these processors, a public data sheet of 642 pages and a
register description as data, and the Raspberry Pi Pico is a board that people have at home. Real programs for it exist in great number.

## Non-Goals

- The larger M-profile processors (Armv7-M, Armv8-M). They get trees of their own and may use this engine's parts.
- Analogue behaviour, and the debug port of the processor.

## Acceptance Criteria

- The processor runs every instruction of the architecture, and is compared with a second model that this project did not write.
- Each device of the chip has a dossier, a book and a model, with every rule checked in both directions.
- A program that was built for the Pico, not for this project, runs on the modelled board.

## Task Tree

- ID: `MCU-RP2040.1` — **the processor**
  Status: `active` (`2026-12-30`)
  Goal: the Cortex-M0+: the Armv6-M instructions, exceptions, the interrupt controller, the timer and the protection of memory.
  Acceptance: the processor has an engine whose instructions are data, a dossier, a book, and a comparison with a second model.
  Slices: a the engine; b programs as text; c the processor as a registered unit with its dossier and its book; d the gate's report.

  Slice a (`2026-12-30`, `SEMULITH-RP-0001`; evidence target/m0/a): **the engine**, the crate `semulith-armv6m`. `definitions/arm/v6m.sexp` has the 86 encodings
  of the architecture, each with its diagram, effect and cycles; `scripts/gen_thumb.py` makes the decoder and one function of each. Written by hand
  are the arithmetic, the exceptions, the interrupt controller, the timer, the protection of memory and the special registers.

  It is held by three things that do not depend on each other. The tests have 65 functions; one of them runs every 16-bit instruction eight times against
  a second reading of the manual, which was written from the decoding tables and not from the diagrams. `scripts/compare_armv6m.py` runs random programs
  step by step on the engine and on two processors of QEMU, and gives a name to everything that QEMU has beyond this architecture. And each
  line of the crate was changed in turn, to see whether the tests notice.

  The comparison found four mistakes, the second reading none, and the changes about 30 places that no test had looked at. Three decisions
  say what the engine does where the manual leaves it open. The Cortex-M0+ differs from it in two of these places: a late arrival, and a load
  of several registers that an interrupt breaks off.

  Slice b (`2026-12-30`, `SEMULITH-RP-0020`; evidence target/m0/asm): **programs as text**. `semulith_armv6m::asm` is an assembler and its inverse, and both
  read the instruction table of slice a: a line is looked up by the syntax of a row, and its values go into the fields of the row's diagram. The
  generator puts the diagram into the table for that. A program has labels, pools for constants, data and small sums. The tests of the chip and its
  boot program need this, since the project has no other assembler for Arm without a compiler from outside.

  `scripts/compare_thumb_text.py` gives the text of each instruction to LLVM's assembler and compares the bytes. This found one mistake: a shift to the right by
  32 was written with the number 0, which is how the instruction holds it.

  A processor can also make a step without letting time go on (`act`), and its owner says how long it took (`pass`). The RP2040 needs that: its bus makes a
  processor wait for some devices, and one block answers a cycle earlier than a memory.

  Slice c (`2026-12-30`, `SEMULITH-RP-0037`; evidence target/m0/unit; `decision_a-processor-with-its-own-engine-is-held-by-records`): **the processor is a unit**,
  `cortex-m0plus-lab-v0`: Arm's Cortex-M0+ with the options that the RP2040 has. Its dossier has 50 rules, of which the manuals leave 17 open, and 6 things that the
  processor expects of its surroundings. 16 programs with 494 steps are its guests. The record of each was worked out by hand from Arm's manuals before the
  program ran, and names everything that a step changes. All 86 encodings run.

  At the first run the engine and the records differed in four steps. In all four the record was wrong: two lines of the manual's pseudocode, by which an
  exception takes a program off the stack of the process and gives it back, and the moment at which the Thumb bit is lost.

  Two gates learned of such a unit. `EXERCISE-COVERAGE` judges it by its records, and the generator of the materials bill has words for a unit whose
  instructions are data of its own crate. The manuals DDI 0419E and DDI 0484C are adopted materials now.

  `scripts/compare_armv6m.py` ran 3,000 programs with new seeds and found two differences, both of QEMU. A frame that is returned from may have bits
  that this processor does not know; QEMU shows five of them for one step, on a Cortex-M0 too, and the tool knew that of the Cortex-M3 alone. And the
  Cortex-M3 ran a store of 32 bits, which Armv6-M does not have, into the registers of its own protection unit; what that did showed only
  later, in a frame. The tool ends a program at such a store now, as it did at a branch of 32 bits. Its self-test has 13 arms more.

  Known to differ from the chip, and in the book: the real processor turns to a more urgent interrupt while another one begins, and gives up a list of
  registers for an interrupt. The time of a return is in neither manual.

- ID: `MCU-RP2040.2` — **the devices**
  Status: `active` (`2026-12-30`)
  Goal: the devices of the chip: resets, clocks, oscillators, PLLs, pins, the block that both cores share, UART, SPI, I²C, timers, PWM, DMA, the
  programmable input and output, the interface of the flash memory, and the boot program's place.
  Acceptance: each device has its rules, steps that were derived by hand from the data sheet, a positive and a negative check for each rule, and
  planted faults that are all caught.
  Slice a (`2026-12-30`, `SEMULITH-RP-0002`; evidence target/m0/devices/resets): **`rp2040-resets-lab-v0`**, the reset controller, dossier, book and model
  (`crates/semulith-board/src/rp2040_resets.rs`). 17 rules, of which the data sheet leaves 7 open for a board, and 13 expected steps that were derived by hand from it.
  With it comes what every block of the chip has: its registers stand there four times, for writing, toggling, setting and clearing bits, and a narrow store writes the whole word (data sheet §2.1.2 and
  §2.1.4). The rules of the bus are examined by one set of checks for all devices.
  Choice worth naming: a part that the watchdog resets stays held until a program lets it go, as after a power-up. The data sheet does not say it. Rejected: a pulse, which would leave no trace in RESET.
  Slice b (`2026-12-30`, `SEMULITH-RP-0003`; evidence target/m0/devices/xosc): **`rp2040-xosc-lab-v0`**, the crystal oscillator, dossier, book and model
  (`crates/semulith-board/src/rp2040_xosc.rs`). 33 rules, of which the data sheet leaves 14 open for a board, and 18 expected steps that were derived by hand from it.
  Choice worth naming: there is no output until the oscillator is stable. The data sheet says only that the output can be used from then on. A program that switches its clock over too early stands still here.
  Rejected: a clock from the first swing on, with which such a program would run.
  Slice c (`2026-12-30`, `SEMULITH-RP-0004`; evidence target/m0/devices/rosc): **`rp2040-rosc-lab-v0`**, the ring oscillator, dossier, book and model
  (`crates/semulith-board/src/rp2040_rosc.rs`). 43 rules, of which the data sheet leaves 19 open for a board, and 15 expected steps that were derived by hand from it.
  Choice worth naming: the random bits are a fixed sequence, one step for each read, so that a run can be repeated bit for bit. Rejected: bits from the computer that runs the model, which are better random
  numbers and would make every run another one.
  The first reading of this block took 0xAA0, the range after a reset, for an invalid value, because the table names only four others. A program that is not ours showed that this cannot be so: the clock
  driver of Zephyr, an operating system that runs on this chip, writes 0xAA0 back and gives up when BADWRITE is set after it, and then its serial port stays dead. So this point is open in the contract
  now, and the laboratory's choice is that 0xAA0 may be written.
  How much faster a stage is with more drive is the laboratory's curve. It has the shape that the data sheet describes: the second bit does less than the first, and the third less than the second.
  Slice d (`2026-12-30`, `SEMULITH-RP-0005`; evidence target/m0/devices/pll): **`rp2040-pll-lab-v0`**, the PLL, dossier, book and model
  (`crates/semulith-board/src/rp2040_pll.rs`). 23 rules, of which the data sheet leaves 10 open for a board, and 11 expected steps that were derived by hand from it.
  Choice worth naming: a PLL whose settings are outside of the limits of the data sheet never locks, so that a program waits for ever and the mistake shows. Rejected: a PLL that runs anyway, which a real
  one may do a little outside of its limits. A program that relies on it would work here and fail on another chip.
  Slice e (`2026-12-30`, `SEMULITH-RP-0006`; evidence target/m0/devices/clocks): **`rp2040-clocks-lab-v0`**, the clock generators, dossier, book and model
  (`crates/semulith-board/src/rp2040_clocks.rs`). 51 rules, of which the data sheet leaves 24 open for a board, and 24 expected steps that were derived by hand from it.
  Choices worth naming. A switch between two sources takes two cycles of the reference clock, and `SELECTED` reads 0 until then: a program that does not wait goes on with the old clock, and the mistake
  shows. Rejected: a switch at once, which would hide it. A source that is changed under a running clock does no harm here, but the model counts it, because the data sheet says that such a glitch may
  corrupt the logic behind the clock. Rejected: stopping the run, which would make a model of the generators the judge of the program.
  Slice f (`2026-12-30`, `SEMULITH-RP-0007`; evidence target/m0/devices/sio): **`rp2040-sio-lab-v0`**, the block that both processors share, dossier, book and model
  (`crates/semulith-board/src/rp2040_sio.rs`). 60 rules, of which the data sheet leaves 15 open for a board, and 22 expected steps (13 derived by hand from it; the 9 others are its own programs for the interpolators, with the 97 numbers that it prints).
  Choices worth naming. The block is told with each access which processor asks, and holds a divider and two interpolators for each. Two accesses in one cycle come one after the other, processor 0's first, as
  the data sheet says; the chip has to ask in this order. Rejected: a queue of accesses inside the block, which would give the rule two owners. A result that is read before the division is complete gives the
  results of the division before, so the mistake of a program that does not wait shows. Rejected: the new results at once, which would hide it.
  Two places where the data sheet disagrees with itself are in the dossier: how the flags of a mailbox are cleared (text: any write; table: a 1), and how wide the value of a lane reads (table: 24 bits; a
  printed example: 32). The model follows the table in the first and the printed numbers in the second.
  Slice g (`2026-12-30`, `SEMULITH-RP-0008`; evidence target/m0/devices/io): **`rp2040-io-lab-v0`**, the functions of the pins, dossier, book and model
  (`crates/semulith-board/src/rp2040_io.rs`). 30 rules, of which the data sheet leaves 9 open for a board, and 49 expected steps (36 of them the rows of its two tables of functions, and 13 derived by hand from it).
  Choices worth naming. The two banks of pins are one unit: their blocks have the same registers in the same order, only for 30 pins and for six, and the chip has them one behind the other. Rejected: two
  dossiers with the same rules. The table of functions is in the dossier as the data sheet prints it, and the model computes the same from the regular order of the pins. The maker's register description names
  the same function in every cell that the table fills, and 15 more in cells that it leaves empty: a debug port and an outside part for USB. In the model those numbers choose nothing.
  The interrupts see the pad through a switch of their own (Figure 36), so a pin can interrupt on the opposite of what its device sees.
  Slice h (`2026-12-30`, `SEMULITH-RP-0009`; evidence target/m0/devices/pads): **`rp2040-pads-lab-v0`**, the pads, dossier, book and model
  (`crates/semulith-board/src/rp2040_pads.rs`). 23 rules, of which the data sheet leaves 7 open for a board, and 11 expected steps that were derived by hand from it.
  Choices worth naming. Where the data sheet says nothing, a wire that floats is low, and one that two parts drive has the level of the outside part. Both are told by the model, so that the rules of a board
  can refuse such wiring. Rejected: a stop of the machine, because a program may leave an unused pin open, which harms nobody.
  The six pads of the flash memory stand in another order than the six registers of their functions. The checks look at each bank by its own order.
  Slice i (`2026-12-30`, `SEMULITH-RP-0010`; evidence target/m0/devices/timer): **`rp2040-timer-lab-v0`**, the timer, dossier, book and model
  (`crates/semulith-board/src/rp2040_timer.rs`). 32 rules, of which the data sheet leaves 11 open for a board, and 10 expected steps that were derived by hand from it.
  Choice worth naming: an alarm for the present time fires at once. The data sheet says that an alarm fires when the two times are equal, and not whether that takes a tick. Rejected: waiting for the lower
  half to come round, which takes 72 minutes and would hang a program that is one microsecond late.
  The program of the data sheet clears an interrupt at + 0x3000, where other registers lose the bits that are written. So for a flag that place does what the first one does, and this is a rule.
  Ten thousand random steps ran beside a second account of the rules, in which an alarm counts down the ticks that it has left.
  Slice j (`2026-12-30`, `SEMULITH-RP-0011`; evidence target/m0/devices/watchdog): **`rp2040-watchdog-lab-v0`**, the watchdog, dossier, book and model
  (`crates/semulith-board/src/rp2040_watchdog.rs`). 32 rules, of which the data sheet leaves 11 open for a board, and 12 expected steps that were derived by hand from it.
  Choice worth naming: after its own reset the watchdog is off. The data sheet says that the block is not reset when it resets the chip. Taken by the word, its counter would then be 0 with ENABLE still set, and
  the chip would be reset for ever. It also says that the scratch registers persist, as if the others did not. Rejected: the reading by the word, because no program could then find out that the watchdog had
  reset it, which is what REASON is for. A board that knows more can answer it otherwise.
  The counter loses two in each tick. That is an error of the chip, and the model has it, because programs load twice the number.
  The longest time comes out as 8,388,608 ticks, or 8.39 seconds at a microsecond each. The erratum says about 8.3.
  Slice k (`2026-12-30`, `SEMULITH-RP-0012`; evidence target/m0/devices/uart): **`rp2040-uart-lab-v0`**, the serial port, dossier, book and model
  (`crates/semulith-board/src/rp2040_uart.rs`). 79 rules, of which the data sheet leaves 31 open for a board, and 26 expected steps that were derived by hand from the two manuals.
  Choices worth naming. The model works bit by bit, with the levels of its pins, and not character by character as the serial port of the FE310 does. On this chip a pin belongs to a device only through the
  block of the functions, which can turn a signal round, and a program can listen to its own line with another device; a character that never was on a wire could do neither. The price is a pulse for every 16th
  of a bit, and `Uart::advance` skips those that would change nothing. Rejected: characters on the wire, as in the other chip.
  Arm's manual is a source of its own. The section of the data sheet is an excerpt of it, and four points stand only in the original: when a new divisor counts, how the transmit queue is emptied, that any write
  clears the errors, and that the time-out needs its mask. Thirteen rules name it.
  Two open points matter to a driver. Taken by the word, the first character without the queues would never interrupt; and the text about the DMA controller asks for a burst above the level, while its own table
  and example only work at the level. The model answers both in the way in which a program can work.
  Slice l (`2026-12-30`, `SEMULITH-RP-0013`; evidence target/m0/devices/ssi): **`rp2040-ssi-lab-v0`**, the interface of the flash memory, dossier, book and model
  (`crates/semulith-board/src/rp2040_ssi.rs`). 82 rules, of which the data sheet leaves 33 open for a board, and 16 expected steps that were derived by hand from it.
  Choices worth naming. The block puts frames on the same lines as the serial interface of the FE310 (`crates/semulith-board/src/spi.rs`), so the flash memory that was written for that chip answers this one
  without a change: six commands read it through the queues and through the window, and it is erased, written and read back. Rejected: a block that reads the bytes of the memory itself. A program that sends a
  command in the wrong shape would then still get its data.
  Two paths share one engine of stretches: a transfer from the queues passes clock by clock, and `Ssi::fetch` makes the whole transfer of one bus access at once and says how many cycles the bus waits.
  Three points where the data sheet contradicts itself are open rules: the flags after a reset (the table of the registers says 0, their text says that an empty queue sets them), the level at which a burst is
  asked for, and whether the window works over one line. `DMARDLR` is 4 after a reset by the text and 0 by its table; the text names the change, so it is a rule and not open.
  Slice m (`2026-12-30`, `SEMULITH-RP-0014`; evidence target/m0/devices/xip): **`rp2040-xip-lab-v0`**, the cache of the flash memory, dossier, book and model
  (`crates/semulith-board/src/rp2040_xip.rs`). 68 rules, of which the data sheet leaves 24 open for a board, and 17 expected steps that were derived by hand from it.
  Choices worth naming. The cache holds bytes, and not only which addresses it has: a program can use it as an ordinary memory, and what stands there afterwards is read as lines again. Rejected: a model that
  counts hits and misses and takes each word from the flash memory. It would never show a program that forgets to flush after it has written the flash memory, which is the mistake that this block is known for.
  An access says how many cycles the bus waits, and the caller lets them pass. So another processor or the DMA controller can come in between, and waits for the rest.
  The first expected file is the example of the data sheet with its four pairs of numbers, 0 of 1, 1 of 2, 1 of 3 and 2 of 4: only if a write is not counted do they come out.
  Slice n (`2026-12-30`, `SEMULITH-RP-0015`; evidence target/m0/devices/psm): **`rp2040-psm-lab-v0`**, the power-on state machine, dossier, book and model
  (`crates/semulith-board/src/rp2040_psm.rs`). 28 rules, of which the data sheet leaves 11 open for a board, and 14 expected steps that were derived by hand from it.
  Choices worth naming. The block says which parts are out of reset, and the chip resets the others. Rejected: a block that resets them itself. It would have to know every part of the chip.
  A program may stop the ring oscillator when the crystal runs, and its part stays done. By the sentence about waiting alone the whole chip would go into reset then, and the section on that oscillator says how to stop it.
  The second account of the rules in the tests was wrong at first where the model was right: a part that is forced on does not go into reset when the watchdog fires. The rule says so now, and has a check for it.
  Slice o (`2026-12-30`, `SEMULITH-RP-0016`; evidence target/m0/devices/vreg): **`rp2040-vreg-lab-v0`**, the supply and the reset of the chip, dossier, book and model
  (`crates/semulith-board/src/rp2040_vreg.rs`). 40 rules, of which the data sheet leaves 10 open for a board, and 22 expected steps that were derived by hand from it.
  Choices worth naming. The block is told the voltages and does not make them: how fast a voltage follows the regulator depends on the capacitors of the board. Time is given in nanoseconds, since these delays depend on no clock.
  The typical length of each delay is taken from the tables, which print a greatest one too. A program that relies on less than the greatest one may work in the model and fail on a chip, and the open point says so.
  One threshold of the brown-out detection lies above the voltage at which the chip starts. With such a setting the chip is reset at 0.988 V, starts again three microseconds later, and has the old threshold then. A check of the author had
  overlooked it, and the model was right.
  Slice p (`2026-12-30`, `SEMULITH-RP-0017`; evidence target/m0/devices/sys): **`rp2040-sys-lab-v0`**, the identity and the settings of the chip, dossier, book and model
  (`crates/semulith-board/src/rp2040_sys.rs`). 25 rules, of which the data sheet leaves 10 open for a board, and 8 expected steps that were derived by hand from it.
  Choices worth naming. Three small blocks are one unit, since none of them has more than a few rules: `SYSINFO`, `SYSCFG` and `TBMAN`. The unit's table has their offsets from `0x4000_0000`, as the units of the pins have theirs.
  The data sheet prints no value for `CHIP_ID`. The model has the one of the maker's register description, revision 2, and it is an open point: a program reads it to know which errors of the chip it has to work around.
  The data sheet contradicts itself about `PLATFORM` of `SYSINFO`: the overview says that it always reads 1, and by the table a 1 means that the chip is still in an FPGA. The model reads 1. The register of the same name in `TBMAN` is clear.
  Slice q (`2026-12-30`, `SEMULITH-RP-0018`; evidence target/m0/devices/busctrl): **`rp2040-busctrl-lab-v0`**, the arbiters of the bus, dossier, book and model
  (`crates/semulith-board/src/rp2040_busctrl.rs`). 24 rules, of which the data sheet leaves 9 open for a board, and 10 expected steps that were derived by hand from it.
  Choices worth naming. The registers alone would be a block that holds a priority and does nothing with it. So the unit has the arbiters too: whoever drives the bus says which masters want a port, and hears which one is let through.
  The order of the turns is an open point. The data sheet says that masters of the same priority have a port in turn, and does not say who begins.
  A counter is cleared by any value, as the text says, though its type in the table would clear only the bits that are written as 1. The counters of the cache have the same contradiction, and the same answer.
  Slice r (`2026-12-30`, `SEMULITH-RP-0019`; evidence target/m0/devices/nor): **`spi-nor-lab-v0`**, reads of a flash memory without their command. The unit has 44 rules now, 16 of them open, and 17 expected steps.
  A microcontroller that runs its program from such a memory saves eight clocks at each read when it leaves out the command. The mode bits of one read say so for the next, and the second boot stage of a Pico relies on it.
  The data sheet at hand, that of the W25Q128JV, asks for the mode bits Fxh and does not say why. So the rules come from the data sheet of the RP2040: which value goes on, and with which clocks its boot program ends it.
  Choices worth naming. It is a property of the type of memory, and the one of the HiFive1 Rev B does not have it: nothing at hand says that it does, and a program there would notice at once. The same holds for the second status register.
  Without a command the memory cannot know over how many lines the host sends, so it takes its lines as they are in every clock. Rejected: to refuse frames of another form, as after a command. The boot program's way out of this state is such a frame.
  Found on the way: the select pin of another device ended a command that was under way, though the memory's own pin had not moved. It does not any more, and has a test.
  Slice s (`2026-12-30`, `SEMULITH-RP-0024`; evidence target/m0/devices/usb): **`rp2040-usb-lab-v0`**, the USB controller, dossier, book and model
  (`crates/semulith-board/src/rp2040_usb.rs`). 94 rules, of which the data sheet leaves 38 open for a board, and 23 expected steps that were derived by hand from it.
  Why now: the maker's own programs (`blink` and `hello_world`, as they are offered for download) write to this block at their start, and stopped there with a fault.
  Choices worth naming. A packet is whole or damaged; its bits have a length in time and no levels. The host is a trait: it says stretch by stretch what it does with the wires, so that a test, a recording or a model of a computer can be at the other end.
  Both sources look at the kind of data before they look for a buffer. A device that is not ready would then acknowledge new data and lose it. The model looks for the buffer first (`D-USB-ODD-FULL`).
  The maker's register file found a mistake of mine before a test ran: two bits of `SIE_CTRL` were exchanged in the mask of what can be written.

- ID: `MCU-RP2040.3` — **the chip, composed**
  Status: `active` (`2026-12-30`)
  Goal: two processors and the devices on the chip's own address map, with its clocks and its interrupt sources.
  Acceptance: both cores run, wake each other and share the chip as the data sheet says.

  Slice a (`2026-12-30`, `SEMULITH-RP-0021`; evidence target/m0/chip): **the RP2040 as a machine** (`crates/semulith-board/src/rp2040.rs`). Two Cortex-M0+ processors and
  seventeen kinds of devices stand on the address map of the data sheet, with their interrupt lines, their clocks, and the pins. When power comes, the
  supply, the ring oscillator and the power-on state machine bring the chip to its first instruction, and every reset goes back exactly as far as it does there.

  Programs of the tests start the crystal and the PLL and run at 125 MHz, send and receive at the serial ports, see pins and drive them, sleep until an alarm or a
  pin wakes them, run from the flash memory through the cache, and let the watchdog begin them anew. The lines to the flash memory are real lines: a program can take them
  from their interface, and with that the known sequence ends a state in which the memory wants no commands.

  What the data sheet leaves open for the whole is in [`decision_what-the-rp2040-leaves-open.md`](../decisions/decision_what-the-rp2040-leaves-open.md). The largest difference to the real
  chip is there too: two processors at the same memory do not wait for each other yet.

  Slices: a the chip; b its boot program; c what it is made of as data, with the rules that judge it.

  Slice b (`2026-12-30`, `SEMULITH-RP-0022`; evidence target/m0/rom): **the boot program** (`crates/semulith-board/src/rp2040/rom.s`, 1,344 bytes). The chip starts a program from its flash
  memory now: the second stage is read, its checksum is looked at, and it goes on there. The second processor waits for its launch, the watchdog's registers can name a
  program, the button is asked, and other programs find the functions for bits, for memory and for the flash memory in the table that the data sheet describes.

  It is the project's own and written from the data sheet. The real one has a part that may be used on a real chip only, and who has a chip can put its ROM in the place of this one:
  [`decision_the-rp2040-boots-with-an-own-program.md`](../decisions/decision_the-rp2040-boots-with-an-own-program.md).

  Every instruction of the text was left out once, every condition turned round and every small number moved. Two mistakes were found that way. The program could write to the flash memory
  for ever when a piece did not end where a page does. And the chip of slice a brought the memory's data in through a pin that had another function; that is repaired there.

- ID: `MCU-RP2040.4` — **the board**
  Status: `active` (`2026-12-30`)
  Goal: the Raspberry Pi Pico: the chip, its crystal, its flash memory, its light and its button.
  Acceptance: the board's own data sheet gives every connection, and its definition keeps the rules.

  Slice a (`2026-12-30`, `SEMULITH-RP-0023`; evidence target/m0/pico): **a program for the Raspberry Pi Pico runs from the command**: `semulith board run program.elf --board pico-lab-v0`.
  The board's data sheet gives what is around the chip: a crystal of 12 MHz, a flash memory of 2 MiB, a light at pin 25, a button that pulls the select line of the flash memory low, and two pins of
  the supply, 23 (low) and 24 (high while USB gives the power). A terminal listens at the pins 0 and 1, at 115,200 bits a second.

  **Nothing starts a program but the board itself.** The command writes the file into the flash memory, as a person's tool does it, and switches the power on. The boot program checks the first 256 bytes and starts
  them. What a file wants in the chip's own memory is refused, for that holds nothing when the power comes on. `--boot-rom` takes the ROM of a real chip instead of the project's own program.

  **The terminal reads levels, not characters.** It looks at the line in the middle of each bit, as a real one does. A program that sets a wrong rate gets rubbish here too, and the command says at which rate the
  shortest level would have been a bit.

  **When has a program ended?** When each processor stays where it is and nothing can come: no interrupt that it listens to, no tick, no bite of the watchdog, no clock that begins, no character that still leaves. The command then ends with
  status 0; with 1 if a handler for faults stays, a processor is locked up, or the boot program found nothing to start; and with 3 if the steps are spent.

  **Zephyr runs on it**: three programs that its project's public build service made for the real board, and that nobody here had seen before. `hello_world` prints its two lines, the dining philosophers think and eat, and the shell
  answers what a script types. Zephyr's clock driver found the mistake that the ring oscillator's record tells of. These files are not held here; the checksum of each is in the log. Making such runs repeatable is `.5`.

  Choice worth naming: a step is what one processor does next. Rejected: a step for each cycle, which would make a program at 125 MHz spend its steps on waits.
  Not in it: USB, snapshots, and restarts by option, since the board starts again by itself.

  Slices: a the board as a machine and its command; b its description, judged by rules, with a dossier and a book.

  Slice c (`2026-12-31`, `SEMULITH-RP-0025`; evidence target/m0/chipusb, target/m0/usbhost): **a program for the Pico prints over USB, and a computer at the cable shows it**: `--console=usb`.
  The USB controller of `.2` slice s joins the chip: its place on the bus, its clock with both gates, its reset, its interrupt, the power of its memory, and the three pins for the supply of a cable. A computer
  of the project's own is at the other end (`decision_the-computer-at-the-usb-cable.md`): it finds out what the device is, and opens its serial port.

  **The maker's own `hello_world` runs over it**, as the maker built it and as a person drops it onto the board, a UF2 file: the computer finds a device named "Pico" of "Raspberry Pi", number 2e8a:000a, opens its port, and shows the greeting. The program greets every second. Its first greeting comes before a computer can have opened the port, and is lost, as at the real board; the second one is seen.
  The file is not held here; its checksum is in the log.

  **It found a wrong reading of the chip.** The library in it writes to address 0 for the endpoint that has no register of its own. The chip's model answered with a fault. Section 2.6.1 of the data sheet says that such a write "has no effect (no bus fault is
  generated)", and slice a of `.3` is repaired. The command counts these writes, for on most programs they are a mistake.

  **A program file may be a UF2 file.** Such a file can hold programs for several chips, and the board takes the blocks of its own, as the chip's boot program does.

  A known error of the chip is told, not imitated: the processors have to be faster than the USB controller by a tenth (`RP2040-E16`), or the real one may lose something. The command counts the exchanges for which that did not hold.

  Not in it: the maker's `blink`, which starts the analog converter first and stops there until the chip has it.

- ID: `MCU-RP2040.5` — **software on it**
  Status: `pending`
  Goal: programs that were made for the board, up to a small operating system.
  Acceptance: what they print and what they do at the pins is what their sources say.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `MCU-RP2040.1` | `active` | slice d: the gate's report; done: the engine, programs as text, the unit with its dossier and its book |
| 2 | `MCU-RP2040.2` | `active` | slice t: the DMA controller; done: the reset controller, the crystal oscillator, the ring oscillator, the PLL, the clock generators, the block that both processors share, the functions of the pins, the pads, the timer, the watchdog, the serial port, the interface of the flash memory, the cache of the flash memory, the power-on state machine, the supply and the reset of the chip, the identity and the settings of the chip, the arbiters of the bus, reads of a flash memory without their command, the USB controller |
| 3 | `MCU-RP2040.3` | `active` | slice c: what the chip is made of, as data, with the rules that judge it; done: the chip, its boot program |
| 4 | `MCU-RP2040.4` | `active` | slice b: its description, judged by rules; done: the board as a machine and its command, a computer at the USB cable |

## Decisions

- `2026-12-30`: [an Arm instruction is one row of data, and a function is made of it](../decisions/decision_an-armv6m-instruction-is-one-row.md).
- `2026-12-30`: [what the manual calls UNPREDICTABLE is treated as UNDEFINED](../decisions/decision_v6m-unpredictable-is-undefined.md).
- `2026-12-30`: [what the architecture leaves to a processor, and what this one does](../decisions/decision_v6m-what-the-architecture-leaves-open.md).
- `2026-12-30`: [the boot program is the project's own, and an owner can put in the real one](../decisions/decision_the-rp2040-boots-with-an-own-program.md).

## Open Questions

- None.

## Blockers

- None.

## Verification Log

| Date | Leaf | What ran | Result |
| --- | --- | --- | --- |
| `2026-12-30` | `MCU-RP2040.1` a | the crate's tests; random programs against QEMU; every line changed in turn | 65 tests pass; 13,500 programs, 15,393,049 states, 0 differences; 2,520 of 2,520 changes noticed |
| `2026-12-30` | `MCU-RP2040.2` a | the tests, checks and planted faults of the reset controller | 418 tests pass; 60 of 60 faults caught |
| `2026-12-30` | `MCU-RP2040.2` b | the tests, checks and planted faults of the crystal oscillator | 425 tests pass; 76 of 76 faults caught |
| `2026-12-30` | `MCU-RP2040.2` c | the tests, checks and planted faults of the ring oscillator | 434 tests pass; 101 of 101 faults caught |
| `2026-12-30` | `MCU-RP2040.2` d | the tests, checks and planted faults of the PLL | 441 tests pass; 61 of 61 faults caught |
| `2026-12-30` | `MCU-RP2040.2` e | the tests, checks and planted faults of the clock generators | 452 tests pass; 145 of 145 faults caught |
| `2026-12-30` | `MCU-RP2040.2` f | the tests, checks and planted faults of the block that both processors share | 462 tests pass; 148 of 148 faults caught |
| `2026-12-30` | `MCU-RP2040.2` g | the tests, checks and planted faults of the functions of the pins | 472 tests pass; 80 of 80 faults caught |
| `2026-12-30` | `MCU-RP2040.2` h | the tests, checks and planted faults of the pads | 481 tests pass; 48 of 48 faults caught |
| `2026-12-30` | `MCU-RP2040.2` i | the tests, checks and planted faults of the timer | 491 tests pass; 64 of 64 faults caught |
| `2026-12-30` | `MCU-RP2040.2` j | the tests, checks and planted faults of the watchdog | 500 tests pass; 56 of 56 faults caught |
| `2026-12-30` | `MCU-RP2040.2` k | the tests, checks and planted faults of the serial port | 518 tests pass; 206 of 206 faults caught |
| `2026-12-30` | `MCU-RP2040.2` l | the tests, checks and planted faults of the interface of the flash memory | 536 tests pass; 195 of 195 faults caught |
| `2026-12-30` | `MCU-RP2040.2` m | the tests, checks and planted faults of the cache of the flash memory | 548 tests pass; 115 of 115 faults caught |
| `2026-12-30` | `MCU-RP2040.2` n | the tests, checks and planted faults of the power-on state machine | 555 tests pass; 51 of 51 faults caught |
| `2026-12-30` | `MCU-RP2040.2` o | the tests, checks and planted faults of the supply and the reset of the chip | 567 tests pass; 82 of 82 faults caught |
| `2026-12-30` | `MCU-RP2040.2` p | the tests, checks and planted faults of the identity and the settings of the chip | 575 tests pass; 51 of 51 faults caught |
| `2026-12-30` | `MCU-RP2040.2` q | the tests, checks and planted faults of the arbiters of the bus | 585 tests pass; 47 of 47 faults caught |
| `2026-12-30` | `MCU-RP2040.2` r | the tests, checks and planted faults of the flash memory | 593 tests pass; 100 of 100 faults caught |
| `2026-12-30` | `MCU-RP2040.1` b | the crate's tests; the text of every instruction to LLVM's assembler; planted mistakes | 73 tests pass; 112,593 instructions the same, 0 different; 92 of 92 mistakes noticed |
| `2026-12-30` | `MCU-RP2040.3` a | programs on the chip, written with the assembler; planted faults | 642 tests pass, 49 of them the chip's own; 170 of 170 faults caught |
| `2026-12-30` | `MCU-RP2040.3` b | programs that the boot program starts, and calls of its functions; each instruction changed in turn; its bytes against LLVM's assembler | 658 tests pass, 16 of them for the boot program; 636 of 636 changes noticed, 30 others change nothing and the reason of each is written down; 1,344 bytes the same |
| `2026-12-30` | `MCU-RP2040.4` a | the board's, the processor's and the command's tests; three programs of Zephyr; planted faults | 678, 75 and 12 tests pass; Zephyr starts, prints, and its shell answers; 141 of 141 faults caught |
| `2026-12-30` | `MCU-RP2040.2` s | the tests, checks and planted faults of the USB controller | 702 tests pass; 314 of 314 faults caught |
| `2026-12-30` | `MCU-RP2040.1` c | the guests against their records; mistakes planted in the tests, the gate and the comparison; changes of the engine that only the guests judge; random programs against QEMU | 81 tests pass; 41 of 41 mistakes caught; 310 of 420 changes noticed; 3,000 programs and 3,414,494 states, 0 differences |
| `2026-12-31` | `MCU-RP2040.4` c | the chip's, the computer's, the reader's and the command's tests; the maker's program; planted faults | 1492, 3 and 151 tests pass; the greeting comes over USB; 204 of 204 faults caught |

## Commit Log

| Leaf | Commit | What it carries |
| --- | --- | --- |
| `MCU-RP2040.1` a | `SEMULITH-RP-0001` | the crate `semulith-armv6m`, its definition, its generator and the comparison |
| `MCU-RP2040.2` a | `SEMULITH-RP-0002` | the reset controller |
| `MCU-RP2040.2` b | `SEMULITH-RP-0003` | the crystal oscillator |
| `MCU-RP2040.2` c | `SEMULITH-RP-0004` | the ring oscillator |
| `MCU-RP2040.2` d | `SEMULITH-RP-0005` | the PLL |
| `MCU-RP2040.2` e | `SEMULITH-RP-0006` | the clock generators |
| `MCU-RP2040.2` f | `SEMULITH-RP-0007` | the block that both processors share |
| `MCU-RP2040.2` g | `SEMULITH-RP-0008` | the functions of the pins |
| `MCU-RP2040.2` h | `SEMULITH-RP-0009` | the pads |
| `MCU-RP2040.2` i | `SEMULITH-RP-0010` | the timer |
| `MCU-RP2040.2` j | `SEMULITH-RP-0011` | the watchdog |
| `MCU-RP2040.2` k | `SEMULITH-RP-0012` | the serial port |
| `MCU-RP2040.2` l | `SEMULITH-RP-0013` | the interface of the flash memory |
| `MCU-RP2040.2` m | `SEMULITH-RP-0014` | the cache of the flash memory |
| `MCU-RP2040.2` n | `SEMULITH-RP-0015` | the power-on state machine |
| `MCU-RP2040.2` o | `SEMULITH-RP-0016` | the supply and the reset of the chip |
| `MCU-RP2040.2` p | `SEMULITH-RP-0017` | the identity and the settings of the chip |
| `MCU-RP2040.2` q | `SEMULITH-RP-0018` | the arbiters of the bus |
| `MCU-RP2040.2` r | `SEMULITH-RP-0019` | reads of a flash memory without their command |
| `MCU-RP2040.1` b | `SEMULITH-RP-0020` | the assembler, its comparison, and a step whose time the chip decides |
| `MCU-RP2040.3` a | `SEMULITH-RP-0021` | `rp2040.rs`: the chip |
| `MCU-RP2040.3` b | `SEMULITH-RP-0022` | `rom.s` and `rom.rs`: the boot program |
| `MCU-RP2040.4` a | `SEMULITH-RP-0023` | `pico-lab-v0`: `pico.rs`, and `semulith board run --board pico-lab-v0` |
| `MCU-RP2040.2` s | `SEMULITH-RP-0024` | the USB controller |
| `MCU-RP2040.1` c | `SEMULITH-RP-0037` | `profiles/cortex-m0plus-lab-v0/`, `docs/models/cortex-m0plus-lab-v0/`, the guests' test, and the gate that knows such a unit |
| `MCU-RP2040.4` c | `SEMULITH-RP-0025` | `usb_host.rs`, `uf2.rs`, `--console=usb` |

## Acceptance Checklist (filled per leaf at execution time)

`MCU-RP2040.1` slice a (`2026-12-30`, `SEMULITH-RP-0001`):

- [x] **ROOT CAUSE (the issue)** — no Arm processor had a model: `git ls-files definitions/arm crates/semulith-armv6m` named no file.
- [x] **FIX** — `definitions/arm/v6m.sexp`, `schema/instructions.sexp`, `scripts/gen_thumb.py`, `crates/semulith-armv6m/`, `scripts/compare_armv6m.py` with `scripts/armv6m_programs.py`; `DEF-GEN` judges the generated module. `FACT-OWNERSHIP` expected registers of a unit in every crate's `definition.rs`; that pair now names the core, whose module has them.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-armv6m` → `test result: ok. 65 passed; 0 failed`; `GEN-THUMB --self-test: 28 pass / 0 fail`; `ARMV6M-COMPARE --self-test: 6 pass / 0 fail`; 13,500 programs compared, 0 differences.
- [x] **NO REGRESSION** — no other crate changed; `check-definition-gen --self-test` keeps every arm it had and has one more, `0 fail`.
- [x] **LOCKSTEP** — the tree and its row, three decisions, the ownership map, the tool and doctrine tables, the plan's chapter, live documents.

`MCU-RP2040.2` slice a (`2026-12-30`, `SEMULITH-RP-0002`):

- [x] **ROOT CAUSE (the issue)** — the reset controller of the RP2040 had no model: `git ls-files crates/semulith-board/src/rp2040_resets.rs` named no file.
- [x] **FIX** — `profiles/rp2040-resets-lab-v0/`, `docs/models/rp2040-resets-lab-v0/`, `crates/semulith-board/src/rp2040_resets.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`, and what all devices of the chip share in `crates/semulith-board/src/rp2040_bus.rs` with its tests.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 418 passed; 0 failed`, with the 13 expected steps and 34 checks; `python3 -B target/m0/devices/mutate.py resets rp2040_resets` → 60 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 418 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2040.2` slice b (`2026-12-30`, `SEMULITH-RP-0003`):

- [x] **ROOT CAUSE (the issue)** — the crystal oscillator of the RP2040 had no model: `git ls-files crates/semulith-board/src/rp2040_xosc.rs` named no file.
- [x] **FIX** — `profiles/rp2040-xosc-lab-v0/`, `docs/models/rp2040-xosc-lab-v0/`, `crates/semulith-board/src/rp2040_xosc.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 425 passed; 0 failed`, with the 18 expected steps and 66 checks; `python3 -B target/m0/devices/mutate.py xosc rp2040_xosc` → 76 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 425 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2040.2` slice c (`2026-12-30`, `SEMULITH-RP-0004`):

- [x] **ROOT CAUSE (the issue)** — the ring oscillator of the RP2040 had no model: `git ls-files crates/semulith-board/src/rp2040_rosc.rs` named no file.
- [x] **FIX** — `profiles/rp2040-rosc-lab-v0/`, `docs/models/rp2040-rosc-lab-v0/`, `crates/semulith-board/src/rp2040_rosc.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 434 passed; 0 failed`, with the 15 expected steps and 86 checks; `python3 -B target/m0/devices/mutate.py rosc rp2040_rosc` → 101 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 434 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2040.2` slice d (`2026-12-30`, `SEMULITH-RP-0005`):

- [x] **ROOT CAUSE (the issue)** — the PLL of the RP2040 had no model: `git ls-files crates/semulith-board/src/rp2040_pll.rs` named no file.
- [x] **FIX** — `profiles/rp2040-pll-lab-v0/`, `docs/models/rp2040-pll-lab-v0/`, `crates/semulith-board/src/rp2040_pll.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 441 passed; 0 failed`, with the 11 expected steps and 46 checks; `python3 -B target/m0/devices/mutate.py pll rp2040_pll` → 61 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 441 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2040.2` slice e (`2026-12-30`, `SEMULITH-RP-0006`):

- [x] **ROOT CAUSE (the issue)** — the clock generators of the RP2040 had no model: `git ls-files crates/semulith-board/src/rp2040_clocks.rs` named no file.
- [x] **FIX** — `profiles/rp2040-clocks-lab-v0/`, `docs/models/rp2040-clocks-lab-v0/`, `crates/semulith-board/src/rp2040_clocks.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 452 passed; 0 failed`, with the 24 expected steps and 102 checks; `python3 -B target/m0/devices/mutate.py clocks rp2040_clocks` → 145 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 452 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2040.2` slice f (`2026-12-30`, `SEMULITH-RP-0007`):

- [x] **ROOT CAUSE (the issue)** — the block that both processors share of the RP2040 had no model: `git ls-files crates/semulith-board/src/rp2040_sio.rs` named no file.
- [x] **FIX** — `profiles/rp2040-sio-lab-v0/`, `docs/models/rp2040-sio-lab-v0/`, `crates/semulith-board/src/rp2040_sio.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 462 passed; 0 failed`, with the 22 expected steps and 120 checks; `python3 -B target/m0/devices/mutate.py sio rp2040_sio` → 148 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 462 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2040.2` slice g (`2026-12-30`, `SEMULITH-RP-0008`):

- [x] **ROOT CAUSE (the issue)** — the functions of the pins of the RP2040 had no model: `git ls-files crates/semulith-board/src/rp2040_io.rs` named no file.
- [x] **FIX** — `profiles/rp2040-io-lab-v0/`, `docs/models/rp2040-io-lab-v0/`, `crates/semulith-board/src/rp2040_io.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 472 passed; 0 failed`, with the 49 expected steps and 60 checks; `python3 -B target/m0/devices/mutate.py io rp2040_io` → 80 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 472 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2040.2` slice h (`2026-12-30`, `SEMULITH-RP-0009`):

- [x] **ROOT CAUSE (the issue)** — the pads of the RP2040 had no model: `git ls-files crates/semulith-board/src/rp2040_pads.rs` named no file.
- [x] **FIX** — `profiles/rp2040-pads-lab-v0/`, `docs/models/rp2040-pads-lab-v0/`, `crates/semulith-board/src/rp2040_pads.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 481 passed; 0 failed`, with the 11 expected steps and 46 checks; `python3 -B target/m0/devices/mutate.py pads rp2040_pads` → 48 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 481 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2040.2` slice i (`2026-12-30`, `SEMULITH-RP-0010`):

- [x] **ROOT CAUSE (the issue)** — the timer of the RP2040 had no model: `git ls-files crates/semulith-board/src/rp2040_timer.rs` named no file.
- [x] **FIX** — `profiles/rp2040-timer-lab-v0/`, `docs/models/rp2040-timer-lab-v0/`, `crates/semulith-board/src/rp2040_timer.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 491 passed; 0 failed`, with the 10 expected steps and 64 checks; `python3 -B target/m0/devices/mutate.py timer rp2040_timer` → 64 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 491 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2040.2` slice j (`2026-12-30`, `SEMULITH-RP-0011`):

- [x] **ROOT CAUSE (the issue)** — the watchdog of the RP2040 had no model: `git ls-files crates/semulith-board/src/rp2040_watchdog.rs` named no file.
- [x] **FIX** — `profiles/rp2040-watchdog-lab-v0/`, `docs/models/rp2040-watchdog-lab-v0/`, `crates/semulith-board/src/rp2040_watchdog.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 500 passed; 0 failed`, with the 12 expected steps and 64 checks; `python3 -B target/m0/devices/mutate.py watchdog rp2040_watchdog` → 56 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 500 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2040.2` slice k (`2026-12-30`, `SEMULITH-RP-0012`):

- [x] **ROOT CAUSE (the issue)** — the serial port of the RP2040 had no model: `git ls-files crates/semulith-board/src/rp2040_uart.rs` named no file.
- [x] **FIX** — `profiles/rp2040-uart-lab-v0/`, `docs/models/rp2040-uart-lab-v0/`, `crates/semulith-board/src/rp2040_uart.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`, and Arm's manual of the block in `materials/catalog.sexp`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 518 passed; 0 failed`, with the 26 expected steps and 158 checks; `python3 -B target/m0/devices/mutate.py uart rp2040_uart` → 206 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 518 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2040.2` slice l (`2026-12-30`, `SEMULITH-RP-0013`):

- [x] **ROOT CAUSE (the issue)** — the interface of the flash memory of the RP2040 had no model: `git ls-files crates/semulith-board/src/rp2040_ssi.rs` named no file.
- [x] **FIX** — `profiles/rp2040-ssi-lab-v0/`, `docs/models/rp2040-ssi-lab-v0/`, `crates/semulith-board/src/rp2040_ssi.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 536 passed; 0 failed`, with the 16 expected steps and 164 checks; `python3 -B target/m0/devices/mutate.py ssi rp2040_ssi` → 195 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 536 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2040.2` slice m (`2026-12-30`, `SEMULITH-RP-0014`):

- [x] **ROOT CAUSE (the issue)** — the cache of the flash memory of the RP2040 had no model: `git ls-files crates/semulith-board/src/rp2040_xip.rs` named no file.
- [x] **FIX** — `profiles/rp2040-xip-lab-v0/`, `docs/models/rp2040-xip-lab-v0/`, `crates/semulith-board/src/rp2040_xip.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 548 passed; 0 failed`, with the 17 expected steps and 136 checks; `python3 -B target/m0/devices/mutate.py xip rp2040_xip` → 115 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 548 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2040.2` slice n (`2026-12-30`, `SEMULITH-RP-0015`):

- [x] **ROOT CAUSE (the issue)** — the power-on state machine of the RP2040 had no model: `git ls-files crates/semulith-board/src/rp2040_psm.rs` named no file.
- [x] **FIX** — `profiles/rp2040-psm-lab-v0/`, `docs/models/rp2040-psm-lab-v0/`, `crates/semulith-board/src/rp2040_psm.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 555 passed; 0 failed`, with the 14 expected steps and 56 checks; `python3 -B target/m0/devices/mutate.py psm rp2040_psm` → 51 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 555 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2040.2` slice o (`2026-12-30`, `SEMULITH-RP-0016`):

- [x] **ROOT CAUSE (the issue)** — the supply and the reset of the chip of the RP2040 had no model: `git ls-files crates/semulith-board/src/rp2040_vreg.rs` named no file.
- [x] **FIX** — `profiles/rp2040-vreg-lab-v0/`, `docs/models/rp2040-vreg-lab-v0/`, `crates/semulith-board/src/rp2040_vreg.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 567 passed; 0 failed`, with the 22 expected steps and 80 checks; `python3 -B target/m0/devices/mutate.py vreg rp2040_vreg` → 82 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 567 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2040.2` slice p (`2026-12-30`, `SEMULITH-RP-0017`):

- [x] **ROOT CAUSE (the issue)** — the identity and the settings of the chip of the RP2040 had no model: `git ls-files crates/semulith-board/src/rp2040_sys.rs` named no file.
- [x] **FIX** — `profiles/rp2040-sys-lab-v0/`, `docs/models/rp2040-sys-lab-v0/`, `crates/semulith-board/src/rp2040_sys.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 575 passed; 0 failed`, with the 8 expected steps and 50 checks; `python3 -B target/m0/devices/mutate.py sys rp2040_sys` → 51 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 575 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2040.2` slice q (`2026-12-30`, `SEMULITH-RP-0018`):

- [x] **ROOT CAUSE (the issue)** — the arbiters of the bus of the RP2040 had no model: `git ls-files crates/semulith-board/src/rp2040_busctrl.rs` named no file.
- [x] **FIX** — `profiles/rp2040-busctrl-lab-v0/`, `docs/models/rp2040-busctrl-lab-v0/`, `crates/semulith-board/src/rp2040_busctrl.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 585 passed; 0 failed`, with the 10 expected steps and 48 checks; `python3 -B target/m0/devices/mutate.py busctrl rp2040_busctrl` → 47 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 585 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2040.2` slice r (`2026-12-30`, `SEMULITH-RP-0019`):

- [x] **ROOT CAUSE (the issue)** — the flash memory knew no read without its command: `git show HEAD:crates/semulith-board/src/flash.rs | grep -c goes_on` printed `0` (`rc=1`), and its notes said that continuous reading is not modelled.
- [x] **FIX** — `crates/semulith-board/src/flash.rs` with its tests, checks and wrong devices; `profiles/spi-nor-lab-v0/` with five new rules, two changed ones and a second source; its book; `materials/requests.sexp`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 593 passed; 0 failed`, with 40,000 random reads beside a second account; `python3 -B target/m0/devices/mutate.py nor flash` → 100 planted faults, all caught.
- [x] **NO REGRESSION** — the memory of the HiFive1 Rev B behaves as before: its tests and those of its board are among these (`cargo test -p semulith-board`), and none of them had to change.
- [x] **LOCKSTEP** — the unit's dossier and book, the plan's chapter, the request for the missing data sheet, the live documents.

`MCU-RP2040.1` slice b (`2026-12-30`, `SEMULITH-RP-0020`):

- [x] **ROOT CAUSE (the issue)** — a test of the chip would have needed a compiler from outside for each program: `git ls-files crates/semulith-armv6m/src` named no assembler.
- [x] **FIX** — `crates/semulith-armv6m/src/asm.rs`, `examples/text.rs`, `scripts/compare_thumb_text.py`; the diagram in `PATTERNS` by `scripts/gen_thumb.py`; `Processor::act` and `Processor::pass`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-armv6m` → `test result: ok. 73 passed; 0 failed`; `ARMV6M-TEXT --self-test: 11 pass / 0 fail`; 112,593 instructions the same as LLVM's and 0 different; 92 of 92 planted mistakes noticed.
- [x] **NO REGRESSION** — `GEN-THUMB --self-test: 28 pass / 0 fail`; a step does what it did, as the crate's tests and the second reading of the manual in them say.
- [x] **LOCKSTEP** — the tree and its row, the tool table, the plan's chapter, live documents.

`MCU-RP2040.3` slice a (`2026-12-30`, `SEMULITH-RP-0021`):

- [x] **ROOT CAUSE (the issue)** — a processor and seventeen kinds of devices had models, and nothing put them together: `git ls-files crates/semulith-board/src/rp2040.rs` named no file.
- [x] **FIX** — `crates/semulith-board/src/rp2040.rs` with `bus.rs`, `pins.rs`, `flash.rs` and its tests; `Pads::driven` says what a pad drives; the flash memory takes the byte FFh for no command; the crate depends on `semulith-armv6m`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board --lib` → `test result: ok. 642 passed; 0 failed`; `python3 -B target/m0/devices/mutate.py ../chip rp2040` → 170 planted faults, all caught.
- [x] **NO REGRESSION** — the tests of the boards, of the other chip and of the flash memory are among these (`cargo test -p semulith-board`). The one change that they share is the flash memory's: FFh is not counted as an unknown command any more, because hosts send it to end a mode.
- [x] **LOCKSTEP** — a decision record on what the data sheet leaves open, the architecture's table, the plan's chapter, the live documents. The chip has no dossier yet: that is slice c.

`MCU-RP2040.3` slice b (`2026-12-30`, `SEMULITH-RP-0022`):

- [x] **ROOT CAUSE (the issue)** — the chip had an empty ROM, so no program could start from its flash memory: `git ls-files crates/semulith-board/src/rp2040/rom.s` named no file.
- [x] **FIX** — `crates/semulith-board/src/rp2040/rom.s`, `rom.rs` with `own()`, and its tests.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board --lib` → `test result: ok. 658 passed; 0 failed`; 636 of 636 changes of single instructions noticed; `python3 scripts/compare_thumb_text.py rom.s` → rc=0, 1,344 bytes, the same as LLVM's.
- [x] **NO REGRESSION** — the chip's own tests put short programs into the ROM as before and are among those (`cargo test -p semulith-board`).
- [x] **LOCKSTEP** — a decision record that answers the tree's open question, the plan's chapter, the live documents.

`MCU-RP2040.4` slice a (`2026-12-30`, `SEMULITH-RP-0023`):

- [x] **ROOT CAUSE (the issue)** — no board had an RP2040: `git ls-files crates/semulith-board/src/pico.rs` named no file, and the command refused the name, `rc=2`.
- [x] **FIX** — `crates/semulith-board/src/pico.rs` and `pico/line.rs`; `Rp2040::rests` and what it asks the processor, the timer, the watchdog and the serial ports; `elf::parse_arm`; `crates/semulith-cli/src/board/pico.rs`, `--boot-rom`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-cli --test board` → `test result: ok. 12 passed; 0 failed`; `cargo test -p semulith-board --lib` → `678 passed; 0 failed`; `cargo test -p semulith-armv6m` → `75 passed; 0 failed`; 141 planted faults, all caught.
- [x] **NO REGRESSION** — the command's tests of the other boards are among these (`cargo test -p semulith-cli --test board`), and those of the HiFive1 Rev B still hold after its check of the options became one for both.
- [x] **LOCKSTEP** — the book's page "Boards with a microcontroller", `README.md`, the plan's chapter, the toolbox, the live documents. The board has no dossier yet: that is slice b, and the tree says so.

`MCU-RP2040.2` slice s (`2026-12-30`, `SEMULITH-RP-0024`):

- [x] **ROOT CAUSE (the issue)** — the USB controller of the RP2040 had no model: `git ls-files crates/semulith-board/src/rp2040_usb.rs` named no file.
- [x] **FIX** — `profiles/rp2040-usb-lab-v0/`, `docs/models/rp2040-usb-lab-v0/`, `crates/semulith-board/src/rp2040_usb.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 702 passed; 0 failed`, with the 23 expected steps and 188 checks; `python3 -B target/m0/devices/mutate.py usb rp2040_usb` → 314 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 702 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2040.1` slice c (`2026-12-30`, `SEMULITH-RP-0037`):

- [x] **ROOT CAUSE (the issue)** — the processor had an engine and no dossier: `git ls-files profiles | grep -c cortex` counted 0. The coverage gate asked such a unit for a table that it does not have, and answered `NO COMPOSITION`.
- [x] **FIX** — `profiles/cortex-m0plus-lab-v0/`, `docs/models/cortex-m0plus-lab-v0/`, `crates/semulith-armv6m/src/guests.rs` with `guests/checks.rs`; a branch in `xtask/src/check_exercise_coverage.rs` with three arms; `_own_table` in `scripts/gen_model_book.py`; what QEMU has beyond Armv6-M in `scripts/compare_armv6m.py`; the rows of the unit in the registers.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-armv6m` → `test result: ok. 81 passed; 0 failed`, with 494 steps and 112 checks; `python3 -B target/m0/unit/faults.py` → 41 planted mistakes, 41 caught.
- [x] **NO REGRESSION** — `EXERCISE-COVERAGE --self-test: 26 pass / 0 fail`, and 77 of 77 forms of the new unit are exercised; the engine is not changed, and 3,000 random programs do the same on QEMU with 0 differences.
- [x] **LOCKSTEP** — the tree and its row, the decision and its index, README, the architecture's table, the tool table, the list of models, the plan's chapter, live documents.

`MCU-RP2040.4` slice c (`2026-12-31`, `SEMULITH-RP-0025`):

- [x] **ROOT CAUSE (the issue)** — an access to the USB controller was a fault, so a program that prints over USB ended at its first one: `git ls-files crates/semulith-board/src/usb_host.rs` named no file, and the run ended with `rc=1`.
- [x] **FIX** — `crates/semulith-board/src/usb_host.rs`; the controller in `rp2040.rs`, `rp2040/bus.rs`, `rp2040/pins.rs`; `Pico::plug_in` and `pico/outside.rs`; `crates/semulith-verify/src/uf2.rs`; `--console` in `crates/semulith-cli/src/board/pico.rs` and `board/cable.rs`, which the Pico 2 can use too.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board --lib` → `test result: ok. 1492 passed; 0 failed`; `cargo test -p semulith-cli --test board` → `151 passed; 0 failed`; the maker's program with `--console=usb`: `rc=3`, the steps are spent and the greeting is there; 204 planted faults, all caught.
- [x] **NO REGRESSION** — the tests of the other boards and of the Pico's serial line are among these (`cargo test -p semulith-cli --test board`); the same program greets over the serial line too, `rc=3`.
- [x] **LOCKSTEP** — the book's pages on using the command, a decision, the plan's chapter, the toolbox, the live documents.

## Changelog

- `2026-12-31`: `.4` slice c (`SEMULITH-RP-0025`): a program for the Pico prints over USB.
- `2026-12-30`: `.1` slice c (`SEMULITH-RP-0037`): the processor as a unit.
- `2026-12-30`: `.2` slice s done (`SEMULITH-RP-0024`): the USB controller.
- `2026-12-30`: `.4` slice a (`SEMULITH-RP-0023`): the Raspberry Pi Pico runs programs from the command.
- `2026-12-30`: `.3` slice b (`SEMULITH-RP-0022`): the boot program.
- `2026-12-30`: `.3` slice a (`SEMULITH-RP-0021`): the RP2040 as a machine.
- `2026-12-30`: `.1` slice b (`SEMULITH-RP-0020`): programs as text.
- `2026-12-30`: `.2` slice r done (`SEMULITH-RP-0019`): reads of a flash memory without their command.
- `2026-12-30`: `.2` slice q done (`SEMULITH-RP-0018`): the arbiters of the bus.
- `2026-12-30`: `.2` slice p done (`SEMULITH-RP-0017`): the identity and the settings of the chip.
- `2026-12-30`: `.2` slice o done (`SEMULITH-RP-0016`): the supply and the reset of the chip.
- `2026-12-30`: `.2` slice n done (`SEMULITH-RP-0015`): the power-on state machine.
- `2026-12-30`: `.2` slice m done (`SEMULITH-RP-0014`): the cache of the flash memory.
- `2026-12-30`: `.2` slice l done (`SEMULITH-RP-0013`): the interface of the flash memory.
- `2026-12-30`: `.2` slice k done (`SEMULITH-RP-0012`): the serial port.
- `2026-12-30`: `.2` slice j done (`SEMULITH-RP-0011`): the watchdog.
- `2026-12-30`: `.2` slice i done (`SEMULITH-RP-0010`): the timer.
- `2026-12-30`: `.2` slice h done (`SEMULITH-RP-0009`): the pads.
- `2026-12-30`: `.2` slice g done (`SEMULITH-RP-0008`): the functions of the pins.
- `2026-12-30`: `.2` slice f done (`SEMULITH-RP-0007`): the block that both processors share.
- `2026-12-30`: `.2` slice e done (`SEMULITH-RP-0006`): the clock generators.
- `2026-12-30`: `.2` slice d done (`SEMULITH-RP-0005`): the PLL.
- `2026-12-30`: `.2` slice c done (`SEMULITH-RP-0004`): the ring oscillator.
- `2026-12-30`: `.2` slice b done (`SEMULITH-RP-0003`): the crystal oscillator.
- `2026-12-30`: `.2` slice a done (`SEMULITH-RP-0002`): the reset controller.
- `2026-12-30`: `.1` slice a (`SEMULITH-RP-0001`): the engine of the Cortex-M0+.
- `2026-12-30`: opened, from the user's word of that day.
