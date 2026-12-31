# CHANGELOG.md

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

## SEMULITH-ARM-0003 (leaf ARM-ALL.2 slice b) — The Cortex-M4 learns signal processing

A Cortex-M4 can add two pairs of halves or four pairs of bytes at once, multiply halves and add the products up, and stop a sum at the largest number.
Compilers and Arm's own library for signals use these instructions. The engine now has all 69 of them. On a Cortex-M3 they are undefined, as they should be.

A second reading of the manual, written on its own, agrees on every one. Random programs gave the same registers and flags as QEMU's Cortex-M4 at each of
10,380,639 states. 2,731 changes were made to the new lines one at a time, and the tests noticed each one that changes what the processor does.

## SEMULITH-ARM-0002 (leaf ARM-ALL.2 slice a) — The processor of the micro:bit: an engine for the Cortex-M3 and M4

Arm's Cortex-M4 is the processor of the micro:bit V2 and of many other boards. Its engine is a new crate, `semulith-armv7m`. The 266 encodings for whole
numbers stand in `definitions/arm/v7m/`, and a generator makes a function of each. Exceptions with priorities and faults, two stacks, privilege, the
protection of memory and the addresses of single bits are there too.

96 tests pass, and one of them holds a second reading of the manual against the engine. Random programs gave the same registers as QEMU's Cortex-M4 at
each of 11,810,129 states. 9,236 changes were made to the crate one at a time, and the tests noticed each one that changes what the processor does.

One mistake that this work found was in the engine of the Cortex-M0+ as well, and is repaired there: without a reference clock, a bit of the timer's control
register has to read 1 from the reset on. No board has the new processor yet. The instructions for signal processing and floating point follow.

## SEMULITH-AV-0020 (leaf MCU-AVR.1 slice c) — The processor of the Arduino UNO is a unit

`avre-plus-lab-v0` is Microchip's AVR processor as it stands in the ATmega328P. The engine was there, and a chip and a board run on it; now it has a dossier and a book. 47 rules say what it does, and where: 12 of them
answer something that Microchip's manuals leave open.

21 small programs hold it to that. What each of their 373 steps changes was worked out by hand before the program ran, with every register, flag, byte and cycle, and the engine agreed in all of them. 45 mistakes were planted in
these tests, and all were caught. Of 490 changes in the engine, one in six of all that were made for its first step, the
21 programs alone noticed 288; the other tests of the crate notice all of them. 600 new random programs, 1,117,670 steps, do the same on QEMU.

The book has a page for trying single instructions: a short program that you can change and run.

## SEMULITH-AV-0019 (leaf MCU-AVR.4 slice a) — A program for the Arduino UNO runs

A program that was built for the Arduino UNO R3 runs with `semulith board run program.hex --board uno-r3-lab-v0`. The file is the one that the Arduino program or `avr-gcc` writes. What the program prints comes over a serial line
that a terminal reads level by level, so a wrong rate gives rubbish here too, and the command says so.

The book's page "Boards with a microcontroller" has a first program in C and shows its run. 54 changes to single lines and 63 mistakes planted on purpose were all caught. The maker's boot loader is not here: a program begins at
once. Options for the button and for voltages at the analog pins come later, and so does the board's own dossier.

## SEMULITH-AV-0018 (leaf MCU-AVR.3 slice a) — The Arduino UNO's chip runs programs

The ATmega328P runs as a whole: its processor, its ports, three timers, serial port, the three-wire and the two-wire interface, converter, comparator, watchdog, EEPROM and program memory. It starts as its fuses say, takes its 25
interrupts in the order of the data sheet, and sleeps and wakes in all six ways. 75 tests run programs on it.

685 changes to single lines of the chip were made on purpose. A test noticed each of them but one, and that one showed a value that nobody needs; it is gone. The first such run left 241 unnoticed, and most of the tests were written for those. On the way four real
mistakes came to light, among them a watchdog that kept a chip with the Arduino's fuses in an endless restart.

## SEMULITH-AV-0017 (leaf MCU-AVR.2 slice o) — The Arduino UNO can write its own program

The program memory of the ATmega328P has a model. A program at its end, the boot loader, can erase and write it page by page, which is how an Arduino gets a new sketch over its USB cable. The model has the buffer for a page, the four cycles in which the instruction
has to follow its command, the time that a page takes, the section that cannot be read meanwhile, the lock bits, the fuses and the signature.

The contract has 40 rules, and 11 of them are points that the data sheet leaves open. The tests run random boot loaders beside a separate list of all words. Each of 228 changes to single lines of the model was noticed by a test. All devices of the chip have a
model now. Next they are put together with the processor.

## SEMULITH-AV-0016 (leaf MCU-AVR.2 slice n) — The Arduino UNO measures a voltage

The converter of the ATmega328P has a model. It makes a number between 0 and 1023 of the voltage at one of eight pins, which is what Arduino's `analogRead` does. The model has the converter's clock with its seven rates, the times of the first and of every other
conversion, the three voltages that it can compare with, and the seven events that can start it.

The contract has 37 rules, and 10 of them are points that the data sheet leaves open. The tests found one mistake in the model, which is repaired: a second trigger would have been missed. Each of 164 changes to single lines of the model was noticed by a test.

## SEMULITH-AV-0015 (leaf MCU-AVR.2 slice m) — The Arduino UNO compares two voltages

The comparator of the ATmega328P has a model. It says at each moment which of two voltages is the higher one, which is how a program notices that a battery runs low, or takes the time of an edge with timer 1.

The contract has 20 rules, and 7 of them are points that the data sheet leaves open. Each of 59 changes to single lines of the model was noticed by a test.

## SEMULITH-AV-0014 (leaf MCU-AVR.2 slice l) — The Arduino UNO speaks I2C

The two-wire interface of the ATmega328P has a model. Clocks, sensors, small displays and memories are connected this way: two wires for all of them, and each has an address. Arduino's library `Wire` uses it. The model sends and receives as a master and as a
slave, waits for a chip that holds the clock, and gives way when another master wins the bus.

The contract has 54 rules, and 14 of them are points that the data sheet leaves open. In the tests a program reads and writes a memory that knows nothing of the model, another master does the same with the model, and four chips on one bus send each other 240 messages, of
which every one arrives whole. Each of 235 changes to single lines of the model was noticed by a test.

