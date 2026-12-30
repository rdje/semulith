# CHANGELOG.md

## SEMULITH-AV-0004 (leaf MCU-AVR.2 slice b) — A button interrupts the Arduino UNO

A button at a pin can now interrupt a program of the ATmega328P, or wake the chip from its sleep. Two of its pins have an interrupt of their own, for an edge or a low
level, and 23 pins share three that come with any change. The model sets each flag in the clock cycle that the data sheet's timing diagram shows.
The contract has 27 rules, and each of 75 changes to single lines of the model was noticed by a test. The data sheet contradicts itself on one point:
one chapter says that an edge wakes the chip from a deep sleep, and another that only a low level does.

## SEMULITH-AV-0003 (leaf MCU-AVR.2 slice a) — The pins of the Arduino UNO

Everything that an Arduino board does to the world goes through the pins of its microcontroller, and so does its lamp. The ports of the ATmega328P have a
model now. A program makes a pin an output or an input, toggles it with a single write, and reads it back one cycle later, as the data sheet draws it.
The contract has 23 rules, a book and a model, and each of 59 changes to single lines of it was noticed by a test.

## SEMULITH-AV-0002 (leaf MCU-AVR.1 slice b) — Programs for the AVR as text, and one base for both assemblers

The crate `semulith-avr` has an assembler, and its inverse. Both read the instruction table from which the engine is made. What it has in common with the
assembler for Arm is a crate of its own now, `semulith-asm`: labels, values, directives and pools. A further processor adds only its instructions.

The text of each instruction was given to LLVM's assembler. For the AVR 67,034 are the same and none is different, and for Arm 112,593, as many as before
the move. 649 changes were made to the three assemblers one at a time, and the tests noticed all that change what they do.

## SEMULITH-AV-0001 (leaf MCU-AVR.1 slice a) — The first processor of eight bits: an engine for the AVR of the Arduino UNO

The microcontroller of the Arduino UNO is Microchip's ATmega328P, and its processor is an AVR. Its engine is a new crate, `semulith-avr`. The 86
instructions stand in `definitions/avr/avre-plus.sexp`, one row each, with the flags as the manual prints them, and a generator makes a function of each
row. It shares its base with the generator for Arm's instructions.

41 tests pass. Each arithmetic instruction runs with every pair of values, and each instruction with every register that it can name. Random
programs gave the same registers and flags as QEMU's Arduino UNO at each of 254,301 states. 3,019 changes were made to the crate one at a time,
and the tests noticed each one that changes what the processor does. The engine is not yet part of a board, and has no dossier yet.

## SEMULITH-RP-0037 (leaf MCU-RP2040.1 slice c) — The first Arm processor is a unit

`cortex-m0plus-lab-v0` is Arm's Cortex-M0+ as it stands in the RP2040. The engine was there; now it has a dossier and a book. 50 rules say what it does, and
where: 17 of them answer something that Arm's manuals leave open.

16 small programs hold it to that. What each of their 494 steps changes was worked out by hand from the manuals before the program ran, with every
register, flag, word of memory and cycle. At the first run four steps differed, and each time the record was wrong and not the engine.

Each rule names the step that shows it, and what a processor without the rule would have done there. 41 mistakes were planted in these tests, in
the gate and in the comparison with QEMU, and all were caught. Of 420 changes in the engine, the 16 programs alone noticed 310; the other tests of the crate notice the rest.

3,000 new random programs, 3,414,494 steps, do the same on QEMU. Two of them met something that QEMU has beyond this processor and that the
comparison did not know yet; it does now.

The book also says where the model is known to differ from the real processor: when a more urgent interrupt comes while another one begins, and when an
interrupt comes within a list of registers.

## SEMULITH-RP-0024 (leaf MCU-RP2040.2 slice s) — A computer can talk to the RP2040's USB controller

The Raspberry Pi Pico is plugged into a computer with a USB cable, and most of its programs speak through that cable. The controller behind the connector has
a model now, as a device: it answers each packet of a computer with what a program has put in the memory that both share. The contract has 94 rules, a
book and a model, and 314 mistakes planted on purpose were all caught. The standard of the bus is its second source.

## SEMULITH-MP-0002 (leaf MEMORY-POINTER.2) — How the prepared steps land stands in the repository

About forty finished steps wait to be landed: more devices of three microcontrollers, two boards and a second processor family. A script lands one after the other. What it needs, how it
is started and stopped, and what to do after a failure stood only in the notes of one session. A decision record has it now, and `MEMORY.md` names it first. So the work can go on in any harness.

## SEMULITH-RP-0023 (leaf MCU-RP2040.4 slice a) — A program for the Raspberry Pi Pico runs

A program that was built for the Raspberry Pi Pico runs with `semulith board run program.elf --board pico-lab-v0`. The board starts it as the real one does: from its flash memory,
over the chip's boot program. What it prints comes over a serial line that a terminal reads level by level, so a wrong rate gives rubbish here too, and the command says so.

Three programs of Zephyr, an operating system for small machines, run on it as its project built them for the real board: a greeting, the dining philosophers, and a
shell that answers what one types. 141 mistakes planted on purpose were all caught. USB is not there yet, and the board's own dossier comes next.

## SEMULITH-RP-0022 (leaf MCU-RP2040.3 slice b) — The RP2040 starts programs from its flash memory

The chip has a boot program now, 1,344 bytes, written from the data sheet. It reads the start of the flash memory, checks it, and starts it. It lets the second processor
wait until the first one launches it, and it offers the functions for bits, for memory and for writing the flash memory that programs look up there.

It is not the program of the real chip: a part of that one may be used on a real RP2040 only. Who has a chip can put its ROM in. With the project's own there is no USB
and no arithmetic for numbers with a fraction.

Each instruction was changed in turn. The tests noticed 636 of 636 changes that matter. Two mistakes came to light, one here and one in the chip, and both are repaired.

## SEMULITH-RP-0021 (leaf MCU-RP2040.3 slice a) — The Raspberry Pi Pico's chip runs programs

The RP2040 runs as a whole: two Arm processors, their shared block, clocks, resets, timer, watchdog, pins, serial ports, and the flash memory behind its
cache. It starts the way the real one does, from the supply over the ring oscillator to the first instruction. 49 tests run programs on it, and 170 mistakes
planted on purpose were all caught.

An access to a device that has no model yet is a fault and is counted. Two processors that want the same memory in the same cycle do not wait for each
other yet; the decision record names this and every other point that the data sheet leaves open.

## SEMULITH-RP-0020 (leaf MCU-RP2040.1 slice b) — Programs for the Arm processor as text

The crate `semulith-armv6m` has an assembler, and its inverse. Both read the instruction table from which the engine is made, so none of the three can know
an instruction that the others do not. A program can have labels, constants in pools, data and small sums.

The text of each instruction was given to LLVM's assembler: 112,593 are the same and none is different. One mistake was found that way and is
repaired. 92 mistakes were planted, and the tests noticed all of them.

A processor can also make a step without letting time go on. The chip then says how long it took, because its bus is slower for some devices.

## SEMULITH-RP-0019 (leaf MCU-RP2040.2 slice r) — A flash memory that is read without being told to

A microcontroller that runs its program from a serial flash memory sends a command and an address for each read. The Raspberry Pi Pico leaves the command
out: one read tells the memory that the next one is a read too. The model of such a memory can do that now, if the type of memory can, and it leaves that
state in the way the Pico's boot program asks for. 100 mistakes planted on purpose were all caught. The data sheet of the very memory on a Pico is asked for.

## SEMULITH-RP-0018 (leaf MCU-RP2040.2 slice q) — Who comes first on the bus of the RP2040

In the microcontroller of the Raspberry Pi Pico two processors and a DMA controller share the memories. When two of them want the same one, an arbiter
decides. It has a model now, with the priorities that a program can set and the four counters that tell how often somebody had to wait. The contract has
24 rules, a book and a model, and 47 mistakes planted on purpose were all caught.

## SEMULITH-RP-0017 (leaf MCU-RP2040.2 slice p) — What an RP2040 says of itself, and its last switches

A program asks the microcontroller of the Raspberry Pi Pico which revision it is, to know which of its errors it has to work around. That register has a model
now, with two other small blocks: they choose the interrupts that cannot be masked, and switch off memories that are not needed. The contract has 25
rules, a book and a model, and 51 mistakes planted on purpose were all caught.

## SEMULITH-RP-0016 (leaf MCU-RP2040.2 slice o) — The supply of the RP2040, and why it was reset

The microcontroller of the Raspberry Pi Pico makes the voltage for its own core, and holds itself in reset until that voltage is good. This part has a model
now: the voltages a program can select, the detection of a supply that breaks down, the reset pin, and the register that says why the chip has started. The
contract has 40 rules, a book and a model, and 82 mistakes planted on purpose were all caught.

## SEMULITH-RP-0015 (leaf MCU-RP2040.2 slice n) — The sequence that wakes the RP2040

When the microcontroller of the Raspberry Pi Pico gets its power, its parts wake in a fixed order: first an oscillator, then the clocks, the memories, the
bus, and last both processors. This sequence has a model now. A program can hold a part in reset with it, as it does to start the second processor again,
and it chooses what the watchdog resets. The contract has 28 rules, a book and a model, and 51 mistakes planted on purpose were all caught.

## SEMULITH-RP-0014 (leaf MCU-RP2040.2 slice m) — The cache of the RP2040's flash memory

A program of the Raspberry Pi Pico runs from a memory that sends a few bits at a time. Between it and the processors is a cache of 16 KiB, and that has a
model now: which words it has, how long the bus waits for the others, and what a program sees that forgets to empty it after writing the flash memory. The
contract has 68 rules, a book and a model, and 115 mistakes planted on purpose were all caught.

An example of the data sheet reads one word four times and says what two counters show each time. The model shows the same. No board uses it yet.

## SEMULITH-RP-0013 (leaf MCU-RP2040.2 slice l) — The interface of the RP2040 to its flash memory

The Raspberry Pi Pico has no program memory of its own: every program comes over a few wires from a chip beside it. The block that speaks over
them has a model now. A program can send commands by hand through two queues, as the boot ROM of the chip does, or simply read an address, and the
block makes the whole transfer. The contract has 82 rules, a book and a model, and 195 mistakes planted on purpose were all caught.

The flash memory that was written for the FE310 answers it without a change: it is read in six ways, erased, and written. No board uses the block yet.

## SEMULITH-P7-0017 (leaf P7-COMPUTER.5 slice a) — Linux restarts, and only the disk remembers

Linux on the third board can now restart the whole machine while it is busy with its disk and its network. We compared each start with a fresh one from power-on, and they are the same to the byte. The only thing that outlives a restart is the disk, as it should be.

## SEMULITH-RP-0012 (leaf MCU-RP2040.2 slice k) — The serial port of the RP2040

The Raspberry Pi Pico says its first word through a serial port, and that port has a model now. It works bit by bit: it puts each level on the
wire at the right moment, and reads each bit that comes in from three samples, as the chip does. So it also hears a character that is sent a
little too fast, sees a wrong parity bit, and knows a break. The contract has 79 rules, a book and a model, and 206 mistakes planted on
purpose were all caught. No board uses it yet.

Many chips have this port, for it is Arm's. Its original manual is a source of the project from now on.

## SEMULITH-RP-0011 (leaf MCU-RP2040.2 slice j) — The watchdog of the RP2040

The watchdog of the Raspberry Pi Pico restarts the chip when a program hangs. The same block makes the microsecond that the timer counts. It
has a model now: 32 rules, a book, and 56 mistakes planted on purpose, all of them caught. No board uses it yet.

The chip counts two instead of one, which is a known error in it. The model does the same, because programs are written for it.

## SEMULITH-RP-0010 (leaf MCU-RP2040.2 slice i) — The timer of the RP2040

Programs on the Raspberry Pi Pico take the time from one counter of microseconds, and let four alarms wake them. This timer has a model now:
32 rules, a book, and 64 mistakes planted on purpose, all of them caught. No board uses it yet.

An alarm fires when its time is equal to that of the counter. So a program that asks for a time which has just passed waits for 72 minutes, on
the chip and in the model.

## SEMULITH-RP-0009 (leaf MCU-RP2040.2 slice h) — The pads of the RP2040

Between a pin's function and the wire outside stands a pad. A program sets there whether a button needs a resistor, and whether the chip drives
the wire at all. The pads of the chip in the Raspberry Pi Pico have a model now: 23 rules, a book, and 48 mistakes planted on purpose,
all of them caught. Every setting of a pad was tried with everything that can be connected to it.

The model also tells when a wire floats, or when two parts drive it against each other. No board uses it yet.

## SEMULITH-RP-0008 (leaf MCU-RP2040.2 slice g) — The functions of the pins of the RP2040

A device in the chip of the Raspberry Pi Pico has no pin of its own: a program gives it one. The block that does so has a model now. It knows
what each of the 30 pins can be, turns a signal round or forces it if a program asks, and interrupts a processor when a pin changes. The
contract has 30 rules, a book and a model, and 80 mistakes planted on purpose were all caught. No board uses it yet.

The maker's own register data names the same function in every cell of the data sheet's table, and 15 more where the table is empty.

## SEMULITH-RP-0007 (leaf MCU-RP2040.2 slice f) — The block that both processors of the RP2040 share

The chip of the Raspberry Pi Pico has two processors, and a block that both reach in one cycle. It has a model now. The two talk to each other
through its mailboxes and take turns with its 32 locks, a program sets and reads the pins with it, and it divides, which the processors
themselves cannot. The contract has 60 rules, a book and a model, and 148 mistakes planted on purpose were all caught.

The data sheet prints what nine programs give for the small calculators in this block. The model gives the same 97 numbers. No board uses the
block yet.

## SEMULITH-RP-0006 (leaf MCU-RP2040.2 slice e) — The clock generators of the RP2040

Every program for the chip of the Raspberry Pi Pico first sets its clocks. The block that makes them has a model now: ten clocks from two PLLs,
two oscillators and two pins, each with a divider. It revives a system clock that has stopped, and it can measure how fast a clock is. The
contract has 51 rules, a book and a model, and 145 mistakes planted on purpose were all caught. No board uses it yet.

The data sheet contradicts itself in one place: its tables say that a divisor of 0 divides by 65,536, and the maker's own library counts with
16,777,216. The model follows the tables, and the dossier says so.

## SEMULITH-RP-0005 (leaf MCU-RP2040.2 slice d) — The PLL of the RP2040

The chip of the Raspberry Pi Pico makes its 125 MHz out of the 12 MHz of a crystal. The PLL that does this has a model now. A program that asks
for a frequency outside of its limits waits for ever, so the mistake shows. The contract has 23 rules, a book and a model, and 61
mistakes planted on purpose were all caught. No board uses it yet.

## SEMULITH-RP-0004 (leaf MCU-RP2040.2 slice c) — The ring oscillator of the RP2040

The chip of the Raspberry Pi Pico starts with a clock that needs no crystal, a ring of up to eight stages. It has a model now, with the settings
that make it faster, its divider, its pause and its random bits, which are the same in each run so that a run can be repeated. The contract has
43 rules, a book and a model, and 101 mistakes planted on purpose were all caught. No board uses it yet.

## SEMULITH-RP-0003 (leaf MCU-RP2040.2 slice b) — The crystal oscillator of the RP2040

The exact clock of the Raspberry Pi Pico's chip comes from a crystal of 12 MHz. Its oscillator has a model now: a program starts it, waits until it
is stable, and can pause it until an interrupt wakes it. The contract has 33 rules, a book and a model, and 76 mistakes planted on
purpose were all caught. No board uses it yet.

## SEMULITH-RP-0002 (leaf MCU-RP2040.2 slice a) — The first device of the RP2040: its reset controller

The microcontroller of the Raspberry Pi Pico gets its first device. The reset controller holds 25 parts of the chip after a power-up, and a
program lets go what it needs. What all devices of the chip share came with it: each register can be written, toggled, set and cleared bit by
bit. The contract has 17 rules, a book and a model, and 60 mistakes planted on purpose were all caught. No board uses it yet.

## SEMULITH-RP-0001 (leaf MCU-RP2040.1 slice a) — The first Arm processor: an engine for the Cortex-M0+

Arm's Cortex-M0+ is the processor of Raspberry Pi's RP2040 and of many other microcontrollers. Its engine is a new crate, `semulith-armv6m`. The 86
instructions stand in `definitions/arm/v6m.sexp`, one row each, and a generator makes a function of each row. Exceptions, the interrupt controller, the
timer and the protection of memory are there too.

65 tests pass, one of which compares every 16-bit instruction with a second reading of the manual. Random programs gave the same registers as
QEMU's processors at each of 15,393,049 steps. 2,597 changes were made to the crate one at a time, and the tests noticed each one that changes
what the processor does. The engine is not yet part of a board, and has no dossier yet.

## SEMULITH-FE-0011 (leaf MCU-FE310.4 slice a) — A program for a real microcontroller board runs

A program that was built for SiFive's HiFive1 Rev B runs with `semulith board run program.elf --board hifive1b-lab-v0`. The board starts it the way the
real one does, from its flash memory, and shows what it prints. The command also says what is hard to see on a real board, such as a serial port at a wrong
rate. 82 mistakes planted on purpose were all caught. The board's own dossier comes next.

## SEMULITH-FE-0010 (leaf MCU-FE310.3 slice b) — The first microcontroller

The FE310-G002, SiFive's 32-bit microcontroller, runs as a whole: processor, clocks, pins, timers, serial ports, serial interfaces, modulators and
its always-on domain, started the way the real one starts. A program can change its clock, let the chip sleep and be woken by an alarm. 129 mistakes
planted on purpose were all caught. The next slice puts it on its board.

## SEMULITH-FE-0009 (leaf MCU-FE310.3 slice a) — The memory beside the chip that holds its programs

A microcontroller takes its programs from a small memory beside it, over a serial interface. That memory has a model now, with 39 rules from the
data sheet of a part of its kind. Writes take their real time, and a program that does not wait for them gets nothing. 72 mistakes planted on
purpose were all caught. The data sheet of the very part on the HiFive1 Rev B is asked for.

## SEMULITH-XTASK-0122 (leaf XTASK.34) — A busy computer no longer looks like an endless loop

The checks before a commit end a program that never finishes. They judged that by the clock, after seconds, so on a very busy computer they ended good programs too and refused a good commit. They wait half an hour now. Where a check looks for an endless loop on purpose, it counts the processor time that the loop uses.

## SEMULITH-FE-0008 (leaf MCU-FE310.1 slice b) — A 32-bit processor: SiFive's E31

`e31-lab-v0` is the processor of the FE310 microcontroller: RV32IMAC, machine and user mode, protection of physical memory. It is a registered unit with a
dossier and a book, and `semulith run FILE.elf --profile e31-lab-v0` runs a 32-bit program on it. A second reading of the specification says what
30 guests must do in 1,882 steps. The engine, Sail and Spike do so, and each difference that remains is named with its reason.

## SEMULITH-ARM-0001 (tree ARM-ALL) — Every Arm processor, all families

The director wants Semulith to support all Arm processors, without exceptions. The new tree `ARM-ALL` has a leaf for each architecture, from the first ARM to
Armv9-A, with the order of the work. The book has a page, "Every Arm processor", that says for each family what is in work, what is planned and which manuals
are missing. Most of them came on the same day, on six requests of this project.

## SEMULITH-CO-0008 (leaf COSIM.7) — two descriptions of any design are compared, edge by edge

`semulith-compare` starts two simulators that have a design of the same name, gives both the same random inputs, and stops at the first edge at which an output differs. It needs to know nothing of the design. The book's chapter "A design beside a model" shows how it is used.
18 mistakes planted in a timer were all found with four runs of 20,000 edges. One run found 99 in 100.

## SEMULITH-BA-0003 (leaf BOOK-APPARATUS.3) — the book says how Semulith is used

The book has a new part, "Using Semulith": the way from a fresh copy of the project to a program on a board and to Linux, and every command with every option. Tests refuse a commit in which the book and the program differ.
The steps were followed in a fresh clone, which showed that the co-simulation chapter's first step did not build there; that is repaired, and so is an introduction that knew one board of five.

## SEMULITH-CO-0007 (leaf COSIM.5 slice c) — a board beside a design runs 3.2 to 3.5 times as fast

A step of a board whose device runs in another simulator needs five requests. Semulith waited for each answer before it sent the next one. Now it sends the five together, and a step with NEXSIM takes 250 microseconds in place of 805.
Every answer is held against the same rules as before, and every run said the same, word for word. It is still far slower than a model. 28 mistakes planted on purpose were all caught.

## SEMULITH-CO-0006 (leaf COSIM.5 slice b) — NEXSIM changes the inputs of one time together, and behind the design's own work

Two rules of the messages between Semulith and a simulator cannot be seen in any single answer. A small design in SystemVerilog shows them, and the new program `semulith-order` asks a simulator with it. NEXSIM keeps both, 200 times each.
Whoever connects another simulator can ask it the same way. 14 mistakes planted on purpose were all caught.

