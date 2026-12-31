# CHANGELOG.md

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

## SEMULITH-ARM-0005 (leaf ARM-ALL.2 slice d) — Programs for the Cortex-M4 as text

The crate `semulith-armv7m` has an assembler, and its inverse. Both read the instruction table from which the engine is made, so they know what the processor
knows. It has labels, values, pools and IT blocks, and takes the short form of an instruction where there is one.

LLVM's assembler made the same instruction of 175,735 texts, and none is different. 877 changes were made to the assembler one at a time, and the tests noticed
all that change what it does. The other two assemblers use the same base, and their comparisons gave what they gave before. The unit of the Cortex-M4 comes next.

## SEMULITH-ARM-0004 (leaf ARM-ALL.2 slice c) — The Cortex-M4 calculates with floating point

The Cortex-M4 of the micro:bit has a unit for numbers of single precision, and most programs in C use it. Its 53 encodings complete the engine: all 385 of the
processor are there. An interrupt saves the unit's registers at once, or only when its own program uses them, as a program chooses.

The arithmetic was held against the Arm processor of the computer this was written on: 25 million cases gave the same results and flags. Random programs with the
unit gave the same 50 registers as QEMU's Cortex-M4 at each of 14,446,244 states. 3,074 changes were made to the new lines one at a time, and the tests
noticed each one that changes what the processor does. No board has the processor yet; the devices of the micro:bit's chip come next.

## SEMULITH-NR-0012 (leaf MCU-NRF52833.2 slice l) — A program can write into the micro:bit's flash memory

The micro:bit keeps its program in flash memory, and a program can change that memory itself: to keep a setting without power, or to load a new program. The flash and its controller have a
model now. A write can only turn ones into zeros, an erase sets a whole page of 4 KiB to ones, and both take the time that they take in the chip, while a program in the flash stands still.
The contract has 49 rules, and each of 142 changes to single lines was noticed by a test.

## SEMULITH-NR-0011 (leaf MCU-NRF52833.2 slice k) — The micro:bit's slow clock keeps exact time

The chip of the micro:bit has two clocks, and the part that controls them has a model now. A program starts a crystal before it uses the radio, and the slow clock of 32,768 Hz before it counts
seconds. The model gives that clock edge by edge, without a rounding error. It also has the calibration of the oscillator inside the chip and the timer for the next one.
The contract has 61 rules, and each of 160 changes to single lines was noticed by a test.

## SEMULITH-NR-0010 (leaf MCU-NRF52833.2 slice j) — A program for the micro:bit can ask why the chip was reset

The chip of the micro:bit has a power control, and it has a model now. It warns a program before the battery is empty, turns sections of the memory off, and puts the chip into its deepest sleep.
After a reset it says why it came, and two bytes outlive the reset: with them a program leaves a message for the next start. The contract has 54 rules, and each of 202 changes to single
lines was noticed by a test.

## SEMULITH-NR-0009 (leaf MCU-NRF52833.2 slice i) — The micro:bit can measure how warm its chip is

The chip of the micro:bit has a sensor for its own temperature. A program starts a measurement, and 36 microseconds later it reads the result in quarters of a degree. The model of this device takes the
temperature from the board. The specification names seventeen registers for a correction, but gives no formula for them; the book says what the model does instead. The contract has 29 rules, and each
of 47 changes to single lines was noticed by a test.

## SEMULITH-NR-0008 (leaf MCU-NRF52833.2 slice h) — Games on the micro:bit can roll dice, and every run can be repeated

The chip of the micro:bit makes random numbers from thermal noise. The model of this device takes them from a seed, so the same run can be repeated exactly. **They are not secret**: a key
that a program makes from them can be computed by anybody who knows the seed. The contract has 29 rules, and each of 41 changes to single lines was noticed by a test.

## SEMULITH-NR-0007 (leaf MCU-NRF52833.2 slice g) — A program for the micro:bit that hangs is ended by the watchdog

The chip of the micro:bit has a watchdog: a counter that resets the chip at its end. A program that works asks for more time again and again, and up to eight parts of it can be watched at once.
This device has a model now. It can rest while the processor sleeps, and it can give the program a last interrupt just before the reset. The contract has 39 rules, and each of 67
changes to single lines was noticed by a test.

## SEMULITH-NR-0006 (leaf MCU-NRF52833.2 slice f) — The micro:bit can sleep until a chosen moment

A program that has nothing to do lets the chip sleep, and one of three slow counters wakes it. These real-time counters have a model. They follow a clock of 32,768 Hz, also while everything else
rests, and each task takes effect at the edge of that clock which the product specification draws. The contract has 38 rules, and each of 105 changes to single lines was
noticed by a test. In one place the specification's text and its drawing do not agree; the book names it.

## SEMULITH-NR-0005 (leaf MCU-NRF52833.2 slice e) — A pin of the micro:bit that moves by itself

Together with the interconnect, this device moves pins without the processor: a timer can switch a light at an exact moment, and an edge at a pin can start a measurement. Each of its eight
channels is an event for an edge, or three tasks that set, clear or toggle a pin. The contract has 34 rules, and each of 93 changes to single lines was noticed by a test.

## SEMULITH-XTASK-0123 (leaf XTASK.35) — Room for more than 64 dossiers

A check before each commit refused a project with more than 64 dossiers, the folders that say what a model does and where that is written. Each device of a chip has one, so the number was reached. The check takes up to 1024 now.

## SEMULITH-NR-0004 (leaf MCU-NRF52833.2 slice d) — Lights and buttons of the micro:bit

The micro:bit shows its pictures by switching pins, and its buttons are read by them. The two ports of its microcontroller have a model now, with 42 pins. Each pin can be an output of eight
kinds or an input with a pull, and can wait for a level, which even wakes a chip that sleeps deeply. The contract has 25 rules, and each of 124 changes to single
lines was noticed by a test. One of my own checks had been too weak to tell two devices apart; the wrong device that belongs to it showed this at the first run.

## SEMULITH-NR-0003 (leaf MCU-NRF52833.2 slice c) — Devices of the micro:bit start each other

A special part of the micro:bit's microcontroller lets one device start another while the processor sleeps: a button can start a timer, and the timer a measurement. This interconnect has a
model. It has 32 channels, twelve of which are wired for good, and six groups that a task switches on and off together. The contract has 21 rules, and each of 65 changes to
single lines was noticed by a test.

## SEMULITH-NR-0002 (leaf MCU-NRF52833.2 slice b) — A timer for the micro:bit

The timers of the micro:bit's microcontroller have a model. One counts the periods of a clock of 16 MHz or the calls of a task, in 8, 16, 24 or 32 bits. It tells when it has reached one of
up to six values, can stop or start again by itself then, and keeps its value for a program on request. The contract has 37 rules, and each of 120 changes to
single lines was noticed by a test.

## SEMULITH-NR-0001 (leaf MCU-NRF52833.2 slice a) — The first part of the micro:bit

The micro:bit V2 is the next board, and its microcontroller, Nordic's nRF52833, gets its devices one by one. All of them work alike: a program starts a task, and the
device answers with an event, which can interrupt. This is now one module that every device of the chip will use, and the smallest device is there with it: the event generator,
with which programs interrupt themselves. The contract has 17 rules, and each of 74 changes to single lines of the two modules was noticed by a test.

