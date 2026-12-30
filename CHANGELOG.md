# CHANGELOG.md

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

## SEMULITH-AV-0013 (leaf MCU-AVR.2 slice k) — The Arduino UNO can reach a memory card

The SPI port of the ATmega328P has a model. Memory cards, displays and many sensors are connected this way: one chip gives a clock, and with each period of it a bit goes in each direction. The model is a master or a slave, has the four modes of the clock and
both orders of the bits, and becomes a slave by itself when another master wants to speak.

The contract has 35 rules, and 13 of them are points that the data sheet leaves open. The tests compare each cycle of a byte with the two figures of the data sheet in all 64 settings, and two models exchange bytes with each other at every rate that a slave can follow.
Each of 153 changes to single lines of the model was noticed by a test.

## SEMULITH-AV-0012 (leaf MCU-AVR.2 slice j) — The Arduino UNO remembers without a supply

The EEPROM of the ATmega328P has a model: 1024 bytes that stay when the supply goes, where a program keeps its settings. To read a byte stops the processor for four cycles. To write one takes 3.3 milliseconds, in which the program goes on, and a sequence of
two stores within four cycles protects the bytes from a program that has lost its way.

The contract has 37 rules, and 14 of them are points that the data sheet leaves open. In the tests random programs with 120,000 steps in all read, write and reset beside a list of bytes that is kept apart.
Each of 104 changes to single lines of the model was noticed by a test.

## SEMULITH-AV-0011 (leaf MCU-AVR.2 slice i) — The Arduino UNO starts anew when a program hangs

What resets the ATmega328P has a model: the supply when it comes, a supply that falls too low, the button at the pin RESET, and the watchdog. Each leaves a flag, so that a program can see why it starts. The watchdog is a timer with a clock of its own that a
program has to restart now and then. If it does not, the watchdog warns it with an interrupt, or resets the chip, or does both in turn, after 16 milliseconds at the earliest and 8 seconds at the latest.

The contract has 36 rules, and 10 of them are points that the data sheet leaves open. In the tests 400 random programs run beside a list of the times at which each restarted its watchdog, and 200 chips get random supplies and levels at the pin.
Each of 161 changes to single lines of the model was noticed by a test.

## SEMULITH-AV-0010 (leaf MCU-AVR.2 slice h) — The Arduino UNO can sleep

The clock of the ATmega328P has a model, with everything that stops it. Fuses choose where the clock comes from and how long it needs to start. A program can divide it by up to 256, switch single modules off, or put the chip to sleep in six ways, from a short
pause of the processor to a state in which only a pin, the two wires or the watchdog can wake it. That is how a thermometer with a small battery runs for years.

The contract has 45 rules, and 12 of them are points that the data sheet leaves open. The tests have the tables of the data sheet a second time, row by row, and go through all 256 values of the fuse byte and every way to sleep with every cause to wake up.
Each of 225 changes to single lines of the model was noticed by a test.

## SEMULITH-AV-0009 (leaf MCU-AVR.2 slice g) — The Arduino UNO can speak

The serial port of the ATmega328P has a model. It is the way on which an Arduino UNO writes its messages to a computer and gets its programs from it. It sends and receives characters of 5 to 9 bits, finds the bits in a noisy line by a vote of three samples, and
says when a character was lost because nobody read it. It can share a clock with the other side, or lead an SPI bus.

The contract has 48 rules, and 11 of them are points that the data sheet leaves open. One test plays lines to the receiver that are as slow and as fast as the tables of the data sheet allow, at each moment within a sample, and others that are beyond.
Two ports with a common clock talk to each other, and a slave that the test writes itself listens in all four SPI modes. Each of 375 changes to single lines of the model was noticed by a test.

## SEMULITH-AV-0008 (leaf MCU-AVR.2 slice f) — A clock that goes on while the Arduino UNO sleeps

Timer 2 of the ATmega328P has a model. It counts like timer 0, and it can take its beat from a watch crystal in place of the clock of the chip. Then it goes on while the rest of the chip sleeps, and wakes it once in a second, so that a
program can keep the time on very little power.

The contract has 29 rules, and 7 of them are points that the data sheet leaves open. One test lets this timer and timer 0 run the same random programs and compares them cycle by cycle. Another one runs random programs on the crystal, with
sleep between them, and has a list of when each store and each flag is due. Each of 136 changes to single lines of the models was noticed by a test.

## SEMULITH-AV-0007 (leaf MCU-AVR.2 slice e) — The Arduino UNO measures how long a pulse is

Timer 1 of the ATmega328P has a model. It counts to 65,535, makes two pulses whose width a program chooses in steps as fine as that, as a servo motor wants them, and writes down its own count at the moment in which a signal changes. With that a program
measures how long a pulse was.

The contract has 52 rules, and 10 of them are points that the data sheet leaves open. One test draws whole rounds of the counter for every mode from the sentences of the data sheet, and one looks for the edges of random inputs in a list of all
samples. Each of 239 changes to single lines of the model, and of the counter that it shares with timer 0, was noticed by a test.

## SEMULITH-AV-0006 (leaf MCU-AVR.2 slice d) — The Arduino UNO measures time and makes pulses

Timer 0 of the ATmega328P has a model. It counts what the prescaler gives it, interrupts the program at times that the program chooses, and makes pulses of a chosen width at two pins, with which a lamp glows at half its brightness.

The contract has 38 rules, and 8 of them are points that the data sheet leaves open. A test draws whole rounds of the counter for every mode from the sentences of the data sheet, and compares the counter, both outputs and the flags with the
model clock by clock. Each of 168 changes to single lines of the model was noticed by a test.

## SEMULITH-AV-0005 (leaf MCU-AVR.2 slice c) — What the timers of the Arduino UNO count

At 16 MHz a timer of eight bits that counted every cycle would be full after 16 microseconds. So two timers of the ATmega328P share a prescaler: they count every
8th, 64th, 256th or 1024th cycle, or the edges of a pin. It has a model now, with the register that sets it back and can hold it, so that a program
starts both timers together. The contract has 18 rules, and each of 74 changes to single lines of the model was noticed by a test.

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

