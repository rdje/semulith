# CHANGELOG.md

## SEMULITH-PT-0018 (leaf MCU-RP2350.2 slice p) — The identity and the settings of the RP2350

A program for the Raspberry Pi Pico 2 can ask which revision and which package of the chip it runs on, and set the switches that belong to no other
part: pins without a synchroniser, memories that are powered down, the lines of the debug port, and three new ones. The contract has 27 rules, and
51 mistakes planted on purpose were all caught. No board uses it yet.

## SEMULITH-PT-0017 (leaf MCU-RP2350.2 slice o) — The cache of the RP2350

The cache in front of the program memory of the Raspberry Pi Pico 2 has a model. New against the first Pico: it holds what a program writes, and writes
it back later; single lines can be pinned and used as memory of the chip; and a program cares for the lines through a window of addresses. A known fault
of the chip is part of the model: one way to write lines back leaves them at a wrong address. The cache was run with the flash interface and the model of
a flash memory behind it. The contract has 68 rules, and 122 mistakes planted on purpose were all caught. No board uses it yet.

## SEMULITH-CI-0012 (leaf CI-RECOVERY.6) — GitHub's portability check has the tools it needs

One of GitHub's three checks installed Rust without its formatter, and a step that writes part of the Arm processors needs it. The check installs it now.
A rule that already kept every workflow on the same Rust release now also refuses one that leaves such a part out, so the mistake shows here, before
a push.

## SEMULITH-PT-0016 (leaf MCU-RP2350.2 slice n) — The flash interface of the RP2350

The way to the program memory of the Raspberry Pi Pico 2 has a model. A read of the memory's window becomes a transfer over one, two or four lines, the
next one goes on where it ended, and a program can send commands of its own to erase or write the memory. New against the first Pico are a second
memory, writes through the window, and a translation of addresses. The model of a flash memory was read in six ways through it, erased and written. The
contract has 56 rules, and 143 mistakes planted on purpose were all caught. No board uses it yet.

## SEMULITH-CI-0011 (leaf CI-RECOVERY.5) — A fresh copy of the project can be built again

Since the processor of the Raspberry Pi Pico 2 was added, a fresh copy of the project stopped at its first step, and GitHub's three checks with it. A check
compares each RISC-V processor with the public tables of instructions, and it did not know the two instructions that only this processor has. It
does now. The suite that runs before every push now begins with this check, and a comparison that crashes no longer counts as passed.

## SEMULITH-PT-0015 (leaf MCU-RP2350.2 slice m) — The ring oscillator of the RP2350

The chip of the Raspberry Pi Pico 2 starts with a clock that needs no crystal. It has a model now. Against the first Pico the speed of this clock can
change at random, so that nobody reads secrets from the supply current; in the model it is steady, at the mean. The data sheet gives two values for the
divider after a reset, 8 and 32, and the contract leaves that open. It has 48 rules, and 114 mistakes planted on purpose were all caught. No
board uses it yet.

## SEMULITH-PT-0014 (leaf MCU-RP2350.2 slice l) — The power-on state machine of the RP2350

The sequence that wakes the chip of the Raspberry Pi Pico 2 has a model: 25 parts come out of reset one after another, and the processors last. A program
uses it to restart the second processor, and to say what the watchdog restarts. Every bit has moved against the first Pico. The contract has 26
rules, and 61 mistakes planted on purpose were all caught. No board uses it yet.

## SEMULITH-PT-0013 (leaf MCU-RP2350.2 slice k) — The boot RAM of the RP2350

The small memory in which the start program of the Raspberry Pi Pico 2 keeps its data has a model, with the eight locks behind it. Programs built with
the maker's library free these locks before anything else. The contract has 20 rules, and 30 mistakes planted on purpose were all caught. No
board uses it yet.

## SEMULITH-PT-0012 (leaf MCU-RP2350.2 slice j) — The watchdog of the RP2350

The watchdog of the Raspberry Pi Pico 2 has a model: it resets the chip, or parts of it, unless a program comes back in time. It counts one for each
microsecond, where the first Pico's counts two because of a fault, so a program written for that one gives itself twice the time here. A reset of the
whole chip also clears the words that a program had put aside. The contract has 27 rules, and 48 mistakes planted on purpose were all
caught. No board uses it yet.

## SEMULITH-PT-0011 (leaf MCU-RP2350.2 slice i) — The timers of the RP2350

The two timers of the Raspberry Pi Pico 2 have a model. A timer counts microseconds, or the cycles of the processor if a program wants that, and has four
alarms. It can be locked until the next reset. A program for the first Pico that clears an alarm locks this timer instead, because the registers behind
the alarms have moved. The contract has 37 rules, and 97 mistakes planted on purpose were all caught. No board uses it yet.

## SEMULITH-PT-0010 (leaf MCU-RP2350.2 slice h) — The block that both processors of the RP2350 share

The block that the two processors of the Raspberry Pi Pico 2 share has a model. With it a program drives the pins, the processors send each other words
and ring bells, and the timer that a RISC-V system expects runs. Its registers for the pins stand at other offsets than on the first Pico. A fault that
the maker lists is in the model too: some writes release a lock by mistake. The contract has 72 rules, and 146 mistakes planted on purpose
were all caught. The encoder for a video signal is left out, and no board uses the block yet.

## SEMULITH-PT-0009 (leaf MCU-RP2350.2 slice g) — The functions of the RP2350's pins

The pin functions of the Raspberry Pi Pico 2 have a model. A program chooses with them which device has a pin. Most numbers are those of the first Pico,
but the clocks and the power signals of USB have others, and the bits that force a level have moved, so the book lists what differs. The contract has
32 rules, and 94 mistakes planted on purpose were all caught. No board uses it yet.

## SEMULITH-PT-0008 (leaf MCU-RP2350.2 slice f) — The pads of the RP2350

The pads of the Raspberry Pi Pico 2 have a model. A pin of this board does nothing after a power-up until the program opens the latch in front of its
pad, and that is where a program for the first Pico goes wrong. The book shows the line that a button needs, and warns of a fault in the older revision
of the chip. The contract has 30 rules, and 71 mistakes planted on purpose were all caught. No board uses it yet.

## SEMULITH-PT-0007 (leaf MCU-RP2350.2 slice e) — The clock generators of the RP2350

The clock generators of the Raspberry Pi Pico 2 have a model. They make ten clocks and look like those of the first Pico, but a program for the one goes
wrong on the other: a divisor of 1 is another number, and the clocks stand in another order. The book lists the differences and shows how a program sets
the clocks. The contract has 56 rules, and 165 mistakes planted on purpose were all caught. No board uses it yet.

## SEMULITH-PT-0006 (leaf MCU-RP2350.2 slice d) — The PLL of the RP2350

The PLL of the Raspberry Pi Pico 2 has a model. It makes 150 MHz out of the crystal's 12, and unlike the one of the first Pico it notes when it loses
its lock and can interrupt then. The contract has 30 rules and a book that shows how a program starts it. 94 mistakes planted on purpose were
all caught. No board uses it yet.

## SEMULITH-PT-0005 (leaf MCU-RP2350.2 slice c) — The crystal oscillator of the RP2350

The crystal oscillator of the Raspberry Pi Pico 2 has a model. It looks like that of the first Pico and behaves otherwise: a wrong code leaves it as
it is, where the older chip starts it, and its counter only says whether it runs. The contract has 36 rules and a book that shows how a
program starts it. 84 mistakes planted on purpose were all caught. No board uses it yet.

## SEMULITH-PT-0004 (leaf MCU-RP2350.2 slice b) — The tick generators of the RP2350

The timers of the Raspberry Pi Pico 2 count ticks, usually one each microsecond, so that they stay right when a program changes the speed of its
processors. Six generators make them from the reference clock. The contract has 20 rules, a book and a model, which ran beside a second account
of the rules for 20,000 random steps. 37 mistakes planted on purpose were all caught. No board uses it yet.

## SEMULITH-PT-0003 (leaf MCU-RP2350.2 slice a) — The first device of the RP2350: its reset controller

The microcontroller of the Raspberry Pi Pico 2 gets its first device. The reset controller holds 29 parts of the chip after a power-up, and a program
lets go what it needs. The parts have other bits than in the first Pico's chip, so a program for the one lets go the wrong parts on the other. The
contract has 17 rules, a book and a model, and 30 mistakes planted on purpose were all caught. No board uses it yet.

## SEMULITH-PT-0002 (leaf MCU-RP2350.1 slice b) — The RISC-V processor of the Pico 2 has its interrupt controller

The Hazard3 has an interrupt controller of its own, with 52 lines and 16 priorities, and programs for the Pico 2 use it for every device. `hazard3-lab-v0`
has it now. A higher priority interrupts a lower one, a program can force a line by itself, and the book shows how to use it.

Two smaller registers came with it. With `pmpcfgm0` a protected region also binds machine mode, without a lock. `msleep` keeps what is written.

No simulator that this project holds has these parts. 44 test programs with 3,418 steps agree with a second reading of the data sheet. 266 changes were made to the engine's new lines, one at a time: 253 are noticed by its tests, 4 change nothing, each with its reason in a list, and 9 do not compile. The breakpoints
are still missing, and the two instructions with which the chip's cores wait for each other do nothing.

## SEMULITH-PT-0001 (leaf MCU-RP2350.1 slice a) — The RISC-V processor of the Raspberry Pi Pico 2 is a unit

The Pico 2 has the microcontroller RP2350, with two Arm processors and two RISC-V ones, and a program is built for one kind. The RISC-V one, called
Hazard3, is `hazard3-lab-v0` now: 147 instructions, among them bit manipulation and the ones that store or load a list of registers, its control registers with the
chip's own values, and protected memory. Two known faults of the chip are part of it, because programs for the chip live with them.

`semulith run FILE.elf --profile hazard3-lab-v0` runs a program on it.

38 test programs with 2,966 steps agree with a second reading of the documents and, where they can be set to be this chip, with Sail and Spike. 181 changes were made to the engine's new lines, one at a time: 125 are noticed by its tests, 44 change nothing, each with its reason in a list, and 12 do not compile. The
core's own interrupt controller, its power management and its breakpoints are missing, and a program that uses them gets an illegal instruction.

## SEMULITH-NR-0029 (leaf MCU-NRF52833.4 slice g) — A hand for the micro:bit

The file of `--serial-script` can press the buttons of the micro:bit and tilt the board now: `press a`, `release a`, `tilt -1000 0 0`, `pause 100`. These lines stand between those for the keyboard, and each waits for the one before it.

The book has a program in Python that answers a button and a tilt, with the script and the report of the run. 47 changes to single lines and 7 mistakes planted on purpose were all caught.

`pin_logo.is_touched()` said `True` all the time. Now it tells whether a finger is there.

## SEMULITH-NR-0028 (leaf MCU-NRF52833.4 slice f) — The micro:bit keeps a log, and you can save it

A program in Python can keep its measurements with `log`, and `semulith board run FILE --save-data MY_DATA.HTM --board microbit-v2-lab-v0` saves the file that a computer would see on the board. In a browser it shows the table of the measurements.

For this the board's second microcontroller answers on the two wires inside the board now. A program that opens `main.py` for writing no longer waits for ever.

What it says follows the maker's description and, where that is silent, its published program. 272 changes to single lines and 7 mistakes planted on purpose were all caught.

## SEMULITH-NR-0027 (leaf MCU-NRF52833.4 slice e) — The `.hex` files of the editors for the micro:bit run

The editors on the web save one `.hex` file for both versions of the micro:bit. `semulith board run` takes such a file now and runs the part for the V2.

Two files of the maker give exactly the bytes that they should. The book shows two small programs in Python, one for each of two boards, that ask and answer by radio. 23 changes to single lines were all caught.

A program that opens `main.py` for writing waits for ever: it wants something from the board's second microcontroller, which has no model yet. Programs of MakeCode have not been tried.

## SEMULITH-NR-0026 (leaf MCU-NRF52833.4 slice d) — Two micro:bits talk by radio

`semulith board run ONE.hex --by-radio OTHER.hex --board microbit-v2-lab-v0` runs two boards, a metre apart, each with its own program. What one sends by radio arrives at the other. With the original
MicroPython on both, one board sent "hello", and the other one had it and answered.

You type at the first board and see its terminal. What the second one does has to be in its program. At the end the command tells about both. 35 changes to single lines and 15 mistakes planted on purpose were all caught.

## SEMULITH-NR-0025 (leaf MCU-NRF52833.2 slice v) — The micro:bit's chip has its radio, and MicroPython uses it

A program for the micro:bit V2 can use the radio now: it sends packets and listens for them. In the original MicroPython `radio` works: no call of it ends in a fault.
There is only one board in a run yet, so nobody hears what it sends, and nothing arrives. Two boards that talk to each other are next.

In the tests two radios already do. A packet has its preamble, its address, its bytes and its CRC in the air, bit after bit, with the times that the chip's maker gives. The contract has 107 rules,
and each of 748 changes to single lines was noticed by a test. The kinds of radio for long distances and for IEEE 802.15.4 (Zigbee, Thread) have no model.

## SEMULITH-NR-0024 (leaf MCU-NRF52833.2 slice u) — The micro:bit's chip has SPI, and MicroPython uses it

A program for the micro:bit V2 can use SPI now, the way to displays, cards for files and many sensors. It gives the chip a row of bytes in the memory, and the chip sends them while it stores
what the other device answers. In the original MicroPython `spi` works. Nothing answers at its pins yet, so what a program reads there is zeros.

The chip has four such masters. One of them is faster than the others, selects the other device by itself, and says which bytes are commands. The contract has 79 rules, and each of
358 changes to single lines was noticed by a test. Of all that MicroPython can do on the board, only `radio` still ends in a fault.

## SEMULITH-NR-0023 (leaf MCU-NRF52833.2 slice t) — The micro:bit's chip makes pulses, and MicroPython plays music

A program for the micro:bit V2 can use pulses now: a pin that is high for a part of each period. A light is dimmed that way, a servo turns, a strip of lights gets its colours, and the loudspeaker plays.
In the original MicroPython `music`, `speech`, `audio`, `neopixel` and `write_analog` run. The notes have the right pitch at the pin of the loudspeaker. You cannot hear them yet, because nothing listens to that pin.

The chip has four such units with four pins each. A unit takes its values from the memory by itself, one after the other, and can play two rows of them in turn. The contract has 64 rules, and each of
227 changes to single lines was noticed by a test. The interface SPI and the radio are still missing.

## SEMULITH-NR-0022 (leaf MCU-NRF52833.2 slice s) — MicroPython runs on the micro:bit

The original MicroPython of the micro:bit V2 runs, unchanged, from its `.hex` file. It greets, and answers what you type: it calculates, shows a heart on the display, and tells the
temperature and how the board is held. "Using Semulith" in the book says how to start it.

What was missing was the part of the chip that measures a voltage, the analog-to-digital converter. It has a model now, and the chip has it: eight inputs and two supplies, one channel or eight in
turn, the difference of two pins, averages, limits, and the results straight into the memory. The contract has 72 rules, and each of 277 changes to single lines was noticed by a test.
Music, speech and the radio are not there yet: they need parts of the chip that have no model.

## SEMULITH-NR-0021 (leaf MCU-NRF52833.2 slice r) — A micro:bit program can watch its memory

A program that writes where it should not is hard to find. The micro:bit's chip can watch parts of its memory and of its devices, and interrupts the program as soon as the processor
reads or writes there. Nordic's library for the radio protects itself in this way. The unit that does it has a model now, and the chip has the unit.
The contract has 38 rules, and each of 113 changes to single lines was noticed by a test.

## SEMULITH-LC-0059 (leaf LIVE-CONTAINMENT.7) — What a model needs stands beside the model

For each model the project records which kinds of information it needs, and which document covers them. These rows stood in one table for all 79 models, and the table was nearly full. Each model has its own file for
them now, `profiles/UNIT/category-needs.sexp`, and a new model no longer touches a shared one. The rows are the same.

## SEMULITH-NR-0020 (leaf MCU-NRF52833.4 slice b) — A program for the micro:bit V2 runs

A program that was built for the micro:bit V2 runs with `semulith board run program.hex --board microbit-v2-lab-v0`. At the end the command shows the 25 lights, and what the program printed came over
a serial line that a terminal reads level by level.

The book's page "Boards with a microcontroller" has a first program in C that draws a heart, and shows its run. Three programs that others built with Zephyr run too, one of them with a command line that answers.
182 changes to single lines and 50 mistakes planted on purpose were all caught.

MakeCode and MicroPython programs have not been tried. The loudspeaker, the microphone and the radio have no model yet, and an access to one of these devices is a fault that the command names.

## SEMULITH-NR-0019 (leaf MCU-NRF52833.3 slice a) — The micro:bit's chip runs programs

The nRF52833 runs as a whole: an Arm Cortex-M4 with its floating-point unit, the flash with its cache, timers, counters, the watchdog, both kinds of serial port, the master of two wires, and the pins. Its
devices work together without the processor, through an interconnect that lets the event of one start a task of another. 71 tests run programs on it, and each of 537 changes to single
lines was noticed by one of them.

An access to a device that has no model yet is a fault and is counted. The decision record names every point that the product specification leaves open.

## SEMULITH-NR-0018 (leaf MCU-NRF52833.4 slice a) — The micro:bit's motion sensor has a model

A micro:bit knows how it is held and where north is. A sensor of its own on the board measures that, and the chip asks it over two wires. This sensor has a model now. It takes what the
world does to the board, a push or a turn or a magnet, and answers with the numbers that the real one would give at the chosen range and rate. It can keep up to 32 measurements, and
can call the chip when something moves. The contract has 85 rules, and each of 675 changes to single lines was noticed by a test.

## SEMULITH-NR-0017 (leaf MCU-NRF52833.2 slice q) — The micro:bit's chip talks to sensors over two wires

Sensors on a board often share two wires with the chip, the bus that is called I2C. The master of that bus has a model now, line by line: it sends an address, a device answers or does
not, and bytes go one way or the other between the wires and the memory. A device may hold the clock back while it thinks. The contract has 76 rules, and each of 251 changes
to single lines was noticed by a test.

## SEMULITH-NR-0016 (leaf MCU-NRF52833.2 slice p) — The serial port that most programs for the micro:bit print through

The micro:bit's chip has two serial ports at one address. The newer one takes its bytes from the memory. The older one takes them from the program, one at a time, and a great many
programs use it for their messages. It has a model now too: a byte is sent when the program writes it, an event says when the next one can follow, and up to six bytes wait until the
program reads them. The contract has 73 rules, and each of 177 changes to single lines was noticed by a test.

## SEMULITH-NR-0015 (leaf MCU-NRF52833.2 slice o) — The micro:bit's chip knows its own name

Every chip that leaves the factory carries some words that no program can change: which part it is, how much memory it has, a number that no other chip has, and an address for its radio.
A micro:bit makes its own name out of that number, and the start-up code asks for the version of the chip. These registers have a model now, and the one who builds the chip says what stands
there. The contract has 21 rules, and each of 50 changes to single lines was noticed by a test.

## SEMULITH-NR-0014 (leaf MCU-NRF52833.2 slice n) — A micro:bit program can lock parts of the flash memory

A small program that starts first, a loader, must not be damaged by the programs that run after it. The micro:bit's chip lets it name up to eight regions of the flash memory that nobody
can write, or read, until the next reset. These lists have a model now: a processor that touches a locked page gets a bus fault, and a debugger reads zeros there.
The contract has 29 rules, and each of 52 changes to single lines was noticed by a test.

## SEMULITH-NR-0013 (leaf MCU-NRF52833.2 slice m) — The micro:bit's chip can talk over a serial line

A serial line is how a micro:bit writes text to the computer that it is plugged into. Its chip sends and receives without the processor: a program names a place in memory and a length, and
the port moves the bytes by itself. This port has a model now, with its speeds, its parity bit, its one or two stop bits, the two wires that say "wait", and what it reports when a line is
broken or a byte comes too soon. The contract has 72 rules, and each of 373 changes to single lines was noticed by a test.

## SEMULITH-ARM-0006 (leaf ARM-ALL.2 slice e) — The Cortex-M4 of the micro:bit V2 is a unit

`cortex-m4-lab-v0` is Arm's Cortex-M4 as it stands in the nRF52833, the chip of the micro:bit V2. The engine was there; now it has a dossier and a book. 82 rules say what it does,
and where: 21 of them answer something that Arm's manuals leave open.

27 small programs hold it to that. What each of their 1,272 steps changes was worked out by hand before the program ran, with every register, flag, word of memory and
cycle. Where engine and record differed, the record was wrong. All 385 encodings run, and all 293 names of instructions.

39 mistakes were planted in these tests, and all are caught; three were not at first, and the tests became stricter. Of 2,311 changes in the engine, the 27 programs alone
noticed 1,477; the other tests of the crate notice all of them. 2,000 new random programs, 10,197,745 steps, do the same on QEMU. The devices of the chip come next.

