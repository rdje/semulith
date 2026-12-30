# MCU-AVR: the AVR processor of eight bits, the microcontroller ATmega328P, and the Arduino UNO

## Metadata

- Tree ID: `MCU-AVR`
- Status: `active`
- Roadmap lane: `ROADMAP.md`'s north star: model widely, microcontrollers among it
- Gate: none of its own yet
- Depends on: the rules for boards (`BOARD-COMPOSE`), the shape of a chip as `MCU-FE310.3` built it, the generator of `MCU-RP2040.1`
- Unlocks: a processor of eight bits with two memories, the first one here; the many boards with an AVR
- Created: `2026-12-30`
- Owner: repo-local workflow

## Goal

The user's word of `2026-12-25`: as many processors, microcontrollers and boards as possible
([`decision_models-and-boards-before-the-console.md`](../decisions/decision_models-and-boards-before-the-console.md)).

The Arduino UNO R3 is the board with which many people begin. Its microcontroller, Microchip's ATmega328P, has an AVR processor: registers of eight
bits, and a program memory and a data memory apart from each other. Most of its instructions take one cycle. The data sheet has 662 pages and the
manual of the instructions 166. Both are public.

## Non-Goals

- The AVR cores of the XMEGA and of the smallest chips. Their instructions differ, and they get rows of their own when a chip needs them.
- The second microcontroller of the board, which only carries USB to the serial port, as long as no document of it is held.
- Analogue behaviour, and the debug wire.

## Acceptance Criteria

- The processor runs every instruction that the ATmega328P has, and is compared with a second model that this project did not write.
- Each device of the chip has a dossier, a book and a model, with every rule checked in both directions.
- A program that was built for the UNO, not for this project, runs on the modelled board.

## Task Tree

- ID: `MCU-AVR.1` — **the processor**
  Status: `active` (`2026-12-30`)
  Goal: the AVRe+ core of the ATmega328P: its instructions, flags, stack, interrupts, sleep, and the time of each instruction.
  Acceptance: the processor has an engine whose instructions are data, a dossier, a book, and a comparison with a second model.
  Slices: a the engine; b programs as text, with an assembler that shares what it can with the one for Arm; c the processor as a registered unit
  with its dossier and its book; d the gate's report.

  Slice a (`2026-12-30`, `SEMULITH-AV-0001`; evidence target/avr/1a): **the engine**, the crate `semulith-avr`. `definitions/avr/avre-plus.sexp` has the 86
  encodings of the core, each with the manual's opcode, its effect, its flags as they are printed and its cycles, and the 45 other names that the
  manual gives to some of them. `scripts/gen_avr.py` makes the decoder and one function of each row. Written by hand are the registers, which also have
  addresses among the data, the stack, interrupts, sleep and a step.

  The generator for Arm's rows and this one share `scripts/instruction_rows.py`, and the Armv6-M module is byte for byte what it was.

  Three things hold it. The tests have 41 functions: each arithmetic instruction runs with every pair of values against a second formula, and
  each instruction with every register, bit and distance that it can name. `scripts/compare_avr.py` runs random programs on the engine and on QEMU's
  Arduino UNO, state by state. And each line of the crate was changed in turn, to see whether the tests notice.

  That last run showed what the tests had not looked at: at first they used few registers, and a mistake in the number of one could have passed. The
  comparison found no mistake in the engine. It found six things that QEMU 11.1.1 does otherwise, which the tool's own text names.

  Slice b (`2026-12-30`, `SEMULITH-AV-0002`; evidence target/avr/1b): **programs as text**. What every assembler does is a crate now, `semulith-asm`: statements,
  labels, values, directives, pools and the two passes. A processor's crate adds a `Language`, which says how long an instruction is and which bytes
  it has. `semulith_avr::asm` is the second one. It reads the syntax and the diagram of a row, and has an inverse, `text_of`. The assembler for Arm of
  `MCU-RP2040.1` is the first one, moved to the same base.

  The addresses in an AVR text are those of bytes, as in the manual's assembler listings of LLVM and GNU; `pm`, `pm_lo8` and `pm_hi8` give an address in words.

  `scripts/compare_text.py` is what the comparisons with LLVM share. An AVR branch is a number that LLVM's listing leaves open, so the tool reads the
  finished object there.

  The new crate's lines were changed in turn. That showed a condition that no text could tell apart, which is gone, and a check that was only made
  in debug builds: a language that gives another length than it said is refused in each build now, because every label behind it would be wrong.

  Slice c (`2026-12-30`, `SEMULITH-AV-0020`; evidence target/avr/unit): **the processor is a unit**, `avre-plus-lab-v0`: Microchip's AVR of 8 bits with the sizes of the ATmega328P.
  Its dossier has 47 rules, of which the manuals leave 12 open, and 8 things that the processor expects of its surroundings. 21 programs with 373 steps are its
  guests. The record of each was worked out by hand from Microchip's two manuals before the program ran, and names everything that a step changes, also the cycle in which it reached the data.
  All 86 encodings run, and each of the 111 names that a program can write.

  At the first run the engine and the records agreed in every step. The engine had been compared with QEMU before, and the chip runs on it.

  The gates needed nothing new: a unit with a crate of its own is known since `MCU-RP2040.1` slice c.

  The unit's book has a page that shows how a few instructions are run as text, with a whole program that stands in the crate as an example. A test holds both to each other.

- ID: `MCU-AVR.2` — **the devices**
  Status: `done` (`2026-12-30`)
  Goal: the devices of the chip: ports, external interrupts, three timers, serial port, SPI, two-wire interface, converter, comparator, watchdog,
  EEPROM, the program memory that writes itself, and the clock with its ways to sleep.
  Acceptance: each device has its rules, steps that were derived by hand from the data sheet, a positive and a negative check for each rule, and
  planted faults that are all caught.
  Slice a (`2026-12-30`, `SEMULITH-AV-0003`; evidence target/avr/devices/port): **`atmega328p-port-lab-v0`**, the ports, dossier, book and model
  (`crates/semulith-board/src/atmega328p_port.rs`). 23 rules, of which the data sheet leaves 4 open for a board, and 16 expected steps that were derived by hand from it.
  Choices worth naming. A store comes with the bits that it writes, all eight or the one of SBI and CBI. Rejected: that these two read the register and write it back, as on other AVRs. They
  would toggle every pin that is high, and later clear every flag of a register.
  A port does not know which device decides for which pin. It takes what is decided, and the chip will say it by the tables of the data sheet.
  Each device is changed line by line from here on, in a small crate with nothing else in it. This takes less than a minute, so no list of mistakes has to be chosen by hand.
  Slice b (`2026-12-30`, `SEMULITH-AV-0004`; evidence target/avr/devices/exint): **`atmega328p-exint-lab-v0`**, the external interrupts, dossier, book and model
  (`crates/semulith-board/src/atmega328p_exint.rs`). 27 rules, of which the data sheet leaves 6 open for a board, and 23 expected steps that were derived by hand from it.
  Choices worth naming. The data sheet contradicts itself on whether an edge on INT0 or INT1 wakes the chip from a deep sleep: §13 says that it is noticed without a clock, and §10.4, §10.5 and
  note 3 of Table 10-1 name the low level only. The model follows §13, the block's own chapter, and the point is open for a board.
  The flag of a pin that changes comes with the third edge of the clock, as Figure 13-1 draws it. For the two lines the data sheet gives no time, and the model sets their flags at once.
  A chip that sleeps has no clock for the block, so what wakes it is a question of its own (`wakes`) beside what interrupts it (`requests`).
  Slice c (`2026-12-30`, `SEMULITH-AV-0005`; evidence target/avr/devices/prescaler): **`atmega328p-prescaler-lab-v0`**, the prescaler of two timers, dossier, book and model
  (`crates/semulith-board/src/atmega328p_prescaler.rs`). 18 rules, of which the data sheet leaves 3 open for a board, and 14 expected steps that were derived by hand from it.
  Choices worth naming. The prescaler is a unit of its own and no part of a timer, because two timers share it, and its register also sets back the one of timer 2. It does not know what a timer has
  chosen: it says what every choice would count, and the timer picks (`Ticks::of`).
  A store takes effect when its cycle ends, as Figure 14-4 draws it for the pins. The data sheet does not say how many cycles after it was set back the prescaler gives its first clock, so that point is open.
  Slice d (`2026-12-30`, `SEMULITH-AV-0006`; evidence target/avr/devices/timer0): **`atmega328p-timer0-lab-v0`**, timer 0, dossier, book and model
  (`crates/semulith-board/src/atmega328p_timer0.rs`). 38 rules, of which the data sheet leaves 8 open for a board, and 23 expected steps that were derived by hand from it.
  Choices worth naming. The counter is a module of its own, `atmega328p_timer.rs`: a mode is a row of values, and one function does what one clock does. The timers 1 and 2 will use the same one. Everything that a clock does comes from the value that the counter
  had before it, which is how the figures of the chapter draw it.
  The data sheet says of the overflow in the modes with two slopes only that it comes at 0. The next chapter draws it for timer 1 when the counter leaves 0, and the model does the same. The point is open.
  Slice e (`2026-12-30`, `SEMULITH-AV-0007`; evidence target/avr/devices/timer1): **`atmega328p-timer1-lab-v0`**, timer 1, of 16 bits, dossier, book and model
  (`crates/semulith-board/src/atmega328p_timer1.rs`). 52 rules, of which the data sheet leaves 10 open for a board, and 23 expected steps that were derived by hand from it.
  Choices worth naming. The counter is the one of timer 0, and `ICR1` as TOP is one more value of its `Top`. A store reaches the registers when its cycle ends, so the byte that the registers of sixteen bits share is written there too.
  The input goes through the same samples as the pin T1, and the noise canceler looks at the last four of them. The data sheet does not say whether a change of the edge captures by itself. The model says no, and the point is open.
  Slice f (`2026-12-30`, `SEMULITH-AV-0008`; evidence target/avr/devices/timer2): **`atmega328p-timer2-lab-v0`**, timer 2, dossier, book and model
  (`crates/semulith-board/src/atmega328p_timer2.rs`). 29 rules, of which the data sheet leaves 7 open for a board, and 23 expected steps that were derived by hand from it.
  Choices worth naming. The model holds a timer 0 with other addresses, so what the two have in common is written once. What it adds is what lies between the crystal and the program: a prescaler, stores that wait, and flags that come later.
  Two stores can wait for the same edge, and the data sheet does not say which one takes effect first. A random test found that this can be seen: a new compare value waits for the end of the round or not, by the mode. In the model the order is that of the program, and the point is open.
  Slice g (`2026-12-30`, `SEMULITH-AV-0009`; evidence target/avr/devices/usart): **`atmega328p-usart-lab-v0`**, the serial port, dossier, book and model
  (`crates/semulith-board/src/atmega328p_usart.rs`). 48 rules, of which the data sheet leaves 11 open for a board, and 27 expected steps that were derived by hand from it.
  Choices worth naming. Chapter 21, the SPI mode, is in the same unit, because it is the same registers and buffers with another use of the clock. The pins come as one answer for all three, `Pins`, and the board's port turns it into its overrides.
  The data sheet says two things of the flag for a loss, and only one can be true: that it is set when the loss is found, and that it stands between the character before the gap and the one after it. The model takes the second one, and the point is open.
  Slice h (`2026-12-30`, `SEMULITH-AV-0010`; evidence target/avr/devices/clock): **`atmega328p-clock-lab-v0`**, the clock and the ways to sleep, dossier, book and model
  (`crates/semulith-board/src/atmega328p_clock.rs`). 45 rules, of which the data sheet leaves 12 open for a board, and 20 expected steps that were derived by hand from it.
  Choices worth naming. Chapters 9 and 10 are one unit, because the time to wake up comes from the fuses that choose the clock. `MCUCR` is here as a whole, although three chapters have bits in it: a register has one owner, and the ports and the processor ask it.
  The table of the ways to sleep and the text beside it disagree on timer 2 in extended standby, and the text on the watch crystal has other fuse numbers than its own table. The model follows the table for the fuses, and the point about timer 2 is open.
  Slice i (`2026-12-30`, `SEMULITH-AV-0011`; evidence target/avr/devices/reset): **`atmega328p-reset-lab-v0`**, the resets and the watchdog, dossier, book and model
  (`crates/semulith-board/src/atmega328p_reset.rs`). 36 rules, of which the data sheet leaves 10 open for a board, and 21 expected steps that were derived by hand from it.
  Choices worth naming. The unit says when the chip is held and which source did it, and the clock says how long the chip needs afterwards, because the fuses for the clock choose that time. The sequence of two stores uses the same four cycles as the one of the clock.
  A chip whose supply comes while the pin RESET is low may have one flag or two: the data sheet does not say it. The model sets both, and the point is open.
  Slice j (`2026-12-30`, `SEMULITH-AV-0012`; evidence target/avr/devices/eeprom): **`atmega328p-eeprom-lab-v0`**, the EEPROM, dossier, book and model
  (`crates/semulith-board/src/atmega328p_eeprom.rs`). 37 rules, of which the data sheet leaves 14 open for a board, and 14 expected steps that were derived by hand from it.
  Choices worth naming. The three registers for general use are in this unit, because chapter 8 has them. The time of a write is in cycles of the calibrated oscillator, and not in those of the processor, so a board has to give the unit both.
  The data sheet does not say what a byte is that was being written when the supply went. The model erases it, and the point is open: a program that needs to know must keep a sum or two copies.
  Slice k (`2026-12-30`, `SEMULITH-AV-0013`; evidence target/avr/devices/spi): **`atmega328p-spi-lab-v0`**, the SPI port, dossier, book and model
  (`crates/semulith-board/src/atmega328p_spi.rs`). 35 rules, of which the data sheet leaves 13 open for a board, and 17 expected steps that were derived by hand from it.
  Choices worth naming. A slave without a new byte sends back what it received last, as the figure of the two shift registers has it. The text does not say it, so the point is open.
  The table of the overriding signals does not show that MISO depends on SS, and the text does. The model follows the text.
  Slice l (`2026-12-30`, `SEMULITH-AV-0014`; evidence target/avr/devices/twi): **`atmega328p-twi-lab-v0`**, the two-wire interface, dossier, book and model
  (`crates/semulith-board/src/atmega328p_twi.rs`). 54 rules, of which the data sheet leaves 14 open for a board, and 31 expected steps that were derived by hand from it.
  Choices worth naming. The model has only the two wires, and every master counts from their edges. So two masters agree on one clock, and the one that finds a zero where it let a one go has lost, without either knowing of the other.
  The tables have no row for a master that goes on after a no to an address that it wanted to read. The point is open.
  Slice m (`2026-12-30`, `SEMULITH-AV-0015`; evidence target/avr/devices/comparator): **`atmega328p-comparator-lab-v0`**, the comparator, dossier, book and model
  (`crates/semulith-board/src/atmega328p_comparator.rs`). 20 rules, of which the data sheet leaves 7 open for a board, and 10 expected steps that were derived by hand from it.
  Choices worth naming. A voltage is a whole number of microvolts, so a comparison has one answer. The pins of the comparator come from outside, and the chip will say when the converter lends it one of its own.
  Slice n (`2026-12-30`, `SEMULITH-AV-0016`; evidence target/avr/devices/converter): **`atmega328p-converter-lab-v0`**, the converter, dossier, book and model
  (`crates/semulith-board/src/atmega328p_converter.rs`). 37 rules, of which the data sheet leaves 10 open for a board, and 15 expected steps that were derived by hand from it.
  Choices worth naming. The data sheet does not say when the first edge of the converter's clock comes. Half a period fits all the times that it prints, so the point is open with this answer.
  The tests found a mistake of the model: a trigger that went back to 0 was not noted, so a second one would have been missed. It is repaired.
  Slice o (`2026-12-30`, `SEMULITH-AV-0017`; evidence target/avr/devices/flash): **`atmega328p-flash-lab-v0`**, the program memory that writes itself, dossier, book and model
  (`crates/semulith-board/src/atmega328p_flash.rs`). 40 rules, of which the data sheet leaves 11 open for a board, and 16 expected steps that were derived by hand from it.
  Choices worth naming. A write takes its time, and the first section is blocked meanwhile, as on the chip. A program that does not wait for it reads ones and goes astray, which is what the data sheet warns of.
  Addresses come in two kinds here, words for instructions and bytes for LPM and SPM, and each function says which it takes.
  With this slice each device that the leaf names has its rules, its steps, two checks for each rule, and all changed lines noticed. The leaf is done.

- ID: `MCU-AVR.3` — **the chip, composed**
  Status: `active` (`2026-12-30`)
  Goal: the processor and the devices on the chip's own address map, with its fuses, its clock and its interrupt vectors.
  Acceptance: programs run from the reset on, and each interrupt comes at its own vector, in the order of the data sheet.

  Slice a (`2026-12-30`, `SEMULITH-AV-0018`; evidence target/avr/chip): **the ATmega328P as a machine** (`crates/semulith-board/src/atmega328p.rs`): the processor and the fifteen devices on the address map of the data
  sheet, its 25 interrupts in their order, its pins, its fuses, its six ways to sleep, and the way from the supply to the first instruction.

  Programs of the tests blink, count, send and receive characters, talk over two wires and over three to a second chip, measure voltages, sleep until something wakes them, and write the program memory
  from a boot loader. All 87 registers are read before, after a write of ones, and after a reset, and compared with the table at the end of the data sheet.

  **Found on the way** and repaired, each with a test now: the watchdog counted during the start-up time, so that a chip with the fuses of the Arduino UNO began again and again; the crystal of timer 2 went on in the deepest sleeps;
  pins that a reset lets go gave timer 1 an edge; a page whose supply was lost came to its end after all.

  What the data sheet leaves open for the whole is in [`decision_atmega328p-what-the-chip-adds.md`](../decisions/decision_atmega328p-what-the-chip-adds.md).

  Slices: a the chip; b what it is made of as data, with the rules that judge it.

- ID: `MCU-AVR.4` — **the board**
  Status: `active` (`2026-12-30`)
  Goal: the Arduino UNO R3: the chip, its clock of 16 MHz, its lights, its reset button and its serial port.
  Acceptance: the board's schematics give every connection, and its definition keeps the rules.

  Slice a (`2026-12-30`, `SEMULITH-AV-0019`; evidence target/avr/uno): **a program for the Arduino UNO runs from the command**: `semulith board run program.hex --board uno-r3-lab-v0`.
  The board's circuit diagram gives what is around the chip: a resonator of 16 MHz, 5 V, a light behind an amplifier at pin 13, a button at RESET, and a second chip that makes a USB port of the pins 0 and 1.
  A terminal stands in the place of that second chip and reads the levels of the line, at 9,600 bits a second or at `--serial-rate`.

  A program comes as an ELF file or as lines of hexadecimal digits, the two forms in which the Arduino program and `avr-gcc` write it. What it has for the EEPROM goes there. What the board is set up with (fuses, lock bits), and what stands
  in place of the maker's boot loader, is in [`decision_the-laboratorys-arduino-uno.md`](../decisions/decision_the-laboratorys-arduino-uno.md).

  **When has a program ended?** When nothing but the button can move the chip: its interrupts are off, it jumps to where it is or sleeps, the watchdog stands, and no character is on its way. That is how a C program ends after `main`. The command then
  ends with status 0; with 1 if the processor comes to erased memory or to a word that is no instruction; and with 3 if the steps are spent, as for most Arduino programs, which never end.

  The terminal that the Raspberry Pi Pico has is used here too (`serial_line.rs`), and the light has a module of its own (`light.rs`).
  Not in it: options for the button and for voltages, an EEPROM that is kept, and snapshots.

  Slices: a the board as a machine and its command; b its description, judged by rules, with a dossier and a book.

- ID: `MCU-AVR.5` — **software on it**
  Status: `pending`
  Goal: programs that were made for the board.
  Acceptance: what they print and what they do at the pins is what their sources say.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `MCU-AVR.1` | `active` | slice d: the gate's report; done: the engine, programs as text, the unit with its dossier and its book |
| 2 | `MCU-AVR.3` | `active` | slice b: the chip as data; done: the chip runs programs |
| 3 | `MCU-AVR.4` | `active` | slice b: its description, judged by rules; done: the board as a machine, and its command |

## Decisions

- `2026-12-30`: [an AVR instruction is one row too, with words of its own](../decisions/decision_an-avr-instruction-is-one-row-too.md).
- `2026-12-30`: [what the AVR manual leaves open, and what the model does](../decisions/decision_avr-what-the-manual-leaves-open.md).

## Open Questions

- The UNO's boot program and the program of its USB microcontroller are not in the document collection. Their licences have to be read before either
  is used; a program can also be placed into the memory directly.

## Blockers

- None.

## Verification Log

| Date | Leaf | What ran | Result |
| --- | --- | --- | --- |
| `2026-12-30` | `MCU-AVR.1` a | the crate's tests; random programs against QEMU; every line changed in turn | 41 tests pass; 150 programs, 254,301 states, 0 differences; 2,940 of 2,940 changes noticed |
| `2026-12-30` | `MCU-AVR.1` b | the tests of the three crates; the text of every instruction to LLVM's assembler; every line changed in turn | 6 + 48 + 81 tests pass; 67,034 AVR and 112,593 Thumb instructions the same, 0 different; 649 of 649 changes noticed |
| `2026-12-30` | `MCU-AVR.2` a | the tests and checks of the ports; every line of the model changed in turn | 715 tests pass; 59 of 59 changes noticed |
| `2026-12-30` | `MCU-AVR.2` b | the tests and checks of the external interrupts; every line of the model changed in turn | 725 tests pass; 75 of 75 changes noticed |
| `2026-12-30` | `MCU-AVR.2` c | the tests and checks of the prescaler of two timers; every line of the model changed in turn | 734 tests pass; 74 of 74 changes noticed |
| `2026-12-30` | `MCU-AVR.2` d | the tests and checks of timer 0; every line of the model changed in turn | 742 tests pass; 168 of 168 changes noticed |
| `2026-12-30` | `MCU-AVR.2` e | the tests and checks of timer 1, of 16 bits; every line of the model changed in turn | 751 tests pass; 239 of 239 changes noticed |
| `2026-12-30` | `MCU-AVR.2` f | the tests and checks of timer 2; every line of the model changed in turn | 759 tests pass; 136 of 136 changes noticed |
| `2026-12-30` | `MCU-AVR.2` g | the tests and checks of the serial port; every line of the model changed in turn | 775 tests pass; 375 of 375 changes noticed |
| `2026-12-30` | `MCU-AVR.2` h | the tests and checks of the clock and the ways to sleep; every line of the model changed in turn | 786 tests pass; 225 of 225 changes noticed |
| `2026-12-30` | `MCU-AVR.2` i | the tests and checks of the resets and the watchdog; every line of the model changed in turn | 795 tests pass; 161 of 161 changes noticed |
| `2026-12-30` | `MCU-AVR.2` j | the tests and checks of the EEPROM; every line of the model changed in turn | 802 tests pass; 104 of 104 changes noticed |
| `2026-12-30` | `MCU-AVR.2` k | the tests and checks of the SPI port; every line of the model changed in turn | 810 tests pass; 153 of 153 changes noticed |
| `2026-12-30` | `MCU-AVR.2` l | the tests and checks of the two-wire interface; every line of the model changed in turn | 820 tests pass; 235 of 235 changes noticed |
| `2026-12-30` | `MCU-AVR.2` m | the tests and checks of the comparator; every line of the model changed in turn | 826 tests pass; 59 of 59 changes noticed |
| `2026-12-30` | `MCU-AVR.2` n | the tests and checks of the converter; every line of the model changed in turn | 834 tests pass; 164 of 164 changes noticed |
| `2026-12-30` | `MCU-AVR.2` o | the tests and checks of the program memory that writes itself; every line of the model changed in turn | 843 tests pass; 228 of 228 changes noticed |
| `2026-12-30` | `MCU-AVR.3` a | programs on the chip, written with the assembler; every line of it changed in turn | 918 tests pass, 75 of them the chip's own; 684 of 685 changes noticed, and the last one showed a needless value |
| `2026-12-30` | `MCU-AVR.4` a | the board's, the command's and the file readers' tests; the book's example; changed lines and planted faults | 942, 112 and 332 tests pass; the C program of the book greets, answers and ends; 54 of 54 changed lines and 63 of 63 faults caught |
| `2026-12-30` | `MCU-AVR.1` c | the guests against their records; mistakes planted in the tests, the records and the page; changes of the engine that only the guests judge; new random programs against QEMU | 61 + 2 tests pass; 45 of 45 mistakes caught; 288 of 490 changes of the engine noticed by the guests alone; 600 programs and 1,117,670 states, 0 differences |

## Commit Log

| Leaf | Commit | What it carries |
| --- | --- | --- |
| `MCU-AVR.1` a | `SEMULITH-AV-0001` | the crate `semulith-avr`, its definition, its generator and the comparison |
| `MCU-AVR.1` b | `SEMULITH-AV-0002` | the crate `semulith-asm`, the AVR's assembler, and the Thumb assembler on the same base |
| `MCU-AVR.2` a | `SEMULITH-AV-0003` | the ports |
| `MCU-AVR.2` b | `SEMULITH-AV-0004` | the external interrupts |
| `MCU-AVR.2` c | `SEMULITH-AV-0005` | the prescaler of two timers |
| `MCU-AVR.2` d | `SEMULITH-AV-0006` | timer 0 |
| `MCU-AVR.2` e | `SEMULITH-AV-0007` | timer 1, of 16 bits |
| `MCU-AVR.2` f | `SEMULITH-AV-0008` | timer 2 |
| `MCU-AVR.2` g | `SEMULITH-AV-0009` | the serial port |
| `MCU-AVR.2` h | `SEMULITH-AV-0010` | the clock and the ways to sleep |
| `MCU-AVR.2` i | `SEMULITH-AV-0011` | the resets and the watchdog |
| `MCU-AVR.2` j | `SEMULITH-AV-0012` | the EEPROM |
| `MCU-AVR.2` k | `SEMULITH-AV-0013` | the SPI port |
| `MCU-AVR.2` l | `SEMULITH-AV-0014` | the two-wire interface |
| `MCU-AVR.2` m | `SEMULITH-AV-0015` | the comparator |
| `MCU-AVR.2` n | `SEMULITH-AV-0016` | the converter |
| `MCU-AVR.2` o | `SEMULITH-AV-0017` | the program memory that writes itself |
| `MCU-AVR.3` a | `SEMULITH-AV-0018` | `atmega328p.rs`: the chip |
| `MCU-AVR.4` a | `SEMULITH-AV-0019` | `uno-r3-lab-v0`: `uno.rs`, and `semulith board run --board uno-r3-lab-v0` |
| `MCU-AVR.1` c | `SEMULITH-AV-0020` | `profiles/avre-plus-lab-v0/`, `docs/models/avre-plus-lab-v0/`, and the guests' test |

## Acceptance Checklist (filled per leaf at execution time)

`MCU-AVR.1` slice a (`2026-12-30`, `SEMULITH-AV-0001`):

- [x] **ROOT CAUSE (the issue)** — no processor of eight bits had a model: `git ls-files definitions/avr crates/semulith-avr` named no file.
- [x] **FIX** — `definitions/avr/avre-plus.sexp`, `schema/instructions-avr.sexp`, `scripts/gen_avr.py` with `scripts/instruction_rows.py`, `crates/semulith-avr/`, `scripts/compare_avr.py`; `DEF-GEN` judges the generated module, and its functions for a processor's rows now take the processor.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-avr` → `test result: ok. 41 passed; 0 failed`; `GEN-AVR --self-test: 24 pass / 0 fail`; `AVR-COMPARE --self-test: 46 pass / 0 fail`; 150 programs compared, 0 differences.
- [x] **NO REGRESSION** — `python3 scripts/gen_thumb.py --check` rc=0: the Armv6-M module is unchanged by the shared base; `GEN-THUMB --self-test: 28 pass / 0 fail`; `check-definition-gen --self-test` keeps every arm it had and has one more, `0 fail`.
- [x] **LOCKSTEP** — the tree and its row, two decisions, the ownership map, the tool and doctrine tables, the plan's chapter, live documents.

`MCU-AVR.1` slice b (`2026-12-30`, `SEMULITH-AV-0002`):

- [x] **ROOT CAUSE (the issue)** — no program for the AVR could be written without a compiler from outside, and the only assembler was within the crate for Arm: `git ls-files crates/semulith-avr/src/asm.rs crates/semulith-asm` named no file.
- [x] **FIX** — `crates/semulith-asm/`, `crates/semulith-avr/src/asm.rs` with `examples/avr_text.rs`, `crates/semulith-armv6m/src/asm.rs` on the shared base; `scripts/compare_text.py`, `scripts/compare_avr_text.py`, `scripts/compare_thumb_text.py`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-asm -p semulith-avr` → `test result: ok. 6 passed; 0 failed` and `test result: ok. 48 passed; 0 failed`; `AVR-TEXT --self-test: 8 pass / 0 fail`; 67,034 instructions and the sample program the same as LLVM's.
- [x] **NO REGRESSION** — `cargo test -p semulith-armv6m` → `test result: ok. 81 passed; 0 failed`; `ARMV6M-TEXT --self-test: 11 pass / 0 fail`; 112,593 Thumb instructions the same as LLVM's, as many as before the move.
- [x] **LOCKSTEP** — the tree and its row, the map of the crates, the tool table, the plan's chapter, live documents.

`MCU-AVR.2` slice a (`2026-12-30`, `SEMULITH-AV-0003`):

- [x] **ROOT CAUSE (the issue)** — the ports of the ATmega328P had no model: `git ls-files crates/semulith-board/src/atmega328p_port.rs` named no file.
- [x] **FIX** — `profiles/atmega328p-port-lab-v0/`, `docs/models/atmega328p-port-lab-v0/`, `crates/semulith-board/src/atmega328p_port.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`, `atmega328p_bus.rs` with the rules that all devices of the chip share.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 715 passed; 0 failed`, with the 16 expected steps and 46 checks; `python3 -B target/avr/devices/lines.py port atmega328p_port` → 59 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 715 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-AVR.2` slice b (`2026-12-30`, `SEMULITH-AV-0004`):

- [x] **ROOT CAUSE (the issue)** — the external interrupts of the ATmega328P had no model: `git ls-files crates/semulith-board/src/atmega328p_exint.rs` named no file.
- [x] **FIX** — `profiles/atmega328p-exint-lab-v0/`, `docs/models/atmega328p-exint-lab-v0/`, `crates/semulith-board/src/atmega328p_exint.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 725 passed; 0 failed`, with the 23 expected steps and 54 checks; `python3 -B target/avr/devices/lines.py exint atmega328p_exint` → 75 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 725 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-AVR.2` slice c (`2026-12-30`, `SEMULITH-AV-0005`):

- [x] **ROOT CAUSE (the issue)** — the prescaler of two timers of the ATmega328P had no model: `git ls-files crates/semulith-board/src/atmega328p_prescaler.rs` named no file.
- [x] **FIX** — `profiles/atmega328p-prescaler-lab-v0/`, `docs/models/atmega328p-prescaler-lab-v0/`, `crates/semulith-board/src/atmega328p_prescaler.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 734 passed; 0 failed`, with the 14 expected steps and 36 checks; `python3 -B target/avr/devices/lines.py prescaler atmega328p_prescaler` → 74 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 734 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-AVR.2` slice d (`2026-12-30`, `SEMULITH-AV-0006`):

- [x] **ROOT CAUSE (the issue)** — timer 0 of the ATmega328P had no model: `git ls-files crates/semulith-board/src/atmega328p_timer0.rs` named no file.
- [x] **FIX** — `profiles/atmega328p-timer0-lab-v0/`, `docs/models/atmega328p-timer0-lab-v0/`, `crates/semulith-board/src/atmega328p_timer0.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 742 passed; 0 failed`, with the 23 expected steps and 76 checks; `python3 -B target/avr/devices/lines.py timer0 atmega328p_timer0` → 168 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 742 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-AVR.2` slice e (`2026-12-30`, `SEMULITH-AV-0007`):

- [x] **ROOT CAUSE (the issue)** — timer 1, of 16 bits of the ATmega328P had no model: `git ls-files crates/semulith-board/src/atmega328p_timer1.rs` named no file.
- [x] **FIX** — `profiles/atmega328p-timer1-lab-v0/`, `docs/models/atmega328p-timer1-lab-v0/`, `crates/semulith-board/src/atmega328p_timer1.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`, and `atmega328p_timer.rs`, whose TOP can come from a third register now.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 751 passed; 0 failed`, with the 23 expected steps and 104 checks; `python3 -B target/avr/devices/lines.py timer1 atmega328p_timer1` → 239 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 751 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-AVR.2` slice f (`2026-12-30`, `SEMULITH-AV-0008`):

- [x] **ROOT CAUSE (the issue)** — timer 2 of the ATmega328P had no model: `git ls-files crates/semulith-board/src/atmega328p_timer2.rs` named no file.
- [x] **FIX** — `profiles/atmega328p-timer2-lab-v0/`, `docs/models/atmega328p-timer2-lab-v0/`, `crates/semulith-board/src/atmega328p_timer2.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`, and `atmega328p_timer.rs` and `atmega328p_timer0.rs`, whose counter can be told that a compare register does not match.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 759 passed; 0 failed`, with the 23 expected steps and 58 checks; `python3 -B target/avr/devices/lines.py timer2 atmega328p_timer2` → 136 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 759 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-AVR.2` slice g (`2026-12-30`, `SEMULITH-AV-0009`):

- [x] **ROOT CAUSE (the issue)** — the serial port of the ATmega328P had no model: `git ls-files crates/semulith-board/src/atmega328p_usart.rs` named no file.
- [x] **FIX** — `profiles/atmega328p-usart-lab-v0/`, `docs/models/atmega328p-usart-lab-v0/`, `crates/semulith-board/src/atmega328p_usart.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 775 passed; 0 failed`, with the 27 expected steps and 96 checks; `python3 -B target/avr/devices/lines.py usart atmega328p_usart` → 375 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 775 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-AVR.2` slice h (`2026-12-30`, `SEMULITH-AV-0010`):

- [x] **ROOT CAUSE (the issue)** — the clock and the ways to sleep of the ATmega328P had no model: `git ls-files crates/semulith-board/src/atmega328p_clock.rs` named no file.
- [x] **FIX** — `profiles/atmega328p-clock-lab-v0/`, `docs/models/atmega328p-clock-lab-v0/`, `crates/semulith-board/src/atmega328p_clock.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 786 passed; 0 failed`, with the 20 expected steps and 90 checks; `python3 -B target/avr/devices/lines.py clock atmega328p_clock` → 225 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 786 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-AVR.2` slice i (`2026-12-30`, `SEMULITH-AV-0011`):

- [x] **ROOT CAUSE (the issue)** — the resets and the watchdog of the ATmega328P had no model: `git ls-files crates/semulith-board/src/atmega328p_reset.rs` named no file.
- [x] **FIX** — `profiles/atmega328p-reset-lab-v0/`, `docs/models/atmega328p-reset-lab-v0/`, `crates/semulith-board/src/atmega328p_reset.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 795 passed; 0 failed`, with the 21 expected steps and 72 checks; `python3 -B target/avr/devices/lines.py reset atmega328p_reset` → 161 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 795 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-AVR.2` slice j (`2026-12-30`, `SEMULITH-AV-0012`):

- [x] **ROOT CAUSE (the issue)** — the EEPROM of the ATmega328P had no model: `git ls-files crates/semulith-board/src/atmega328p_eeprom.rs` named no file.
- [x] **FIX** — `profiles/atmega328p-eeprom-lab-v0/`, `docs/models/atmega328p-eeprom-lab-v0/`, `crates/semulith-board/src/atmega328p_eeprom.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 802 passed; 0 failed`, with the 14 expected steps and 74 checks; `python3 -B target/avr/devices/lines.py eeprom atmega328p_eeprom` → 104 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 802 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-AVR.2` slice k (`2026-12-30`, `SEMULITH-AV-0013`):

- [x] **ROOT CAUSE (the issue)** — the SPI port of the ATmega328P had no model: `git ls-files crates/semulith-board/src/atmega328p_spi.rs` named no file.
- [x] **FIX** — `profiles/atmega328p-spi-lab-v0/`, `docs/models/atmega328p-spi-lab-v0/`, `crates/semulith-board/src/atmega328p_spi.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 810 passed; 0 failed`, with the 17 expected steps and 70 checks; `python3 -B target/avr/devices/lines.py spi atmega328p_spi` → 153 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 810 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-AVR.2` slice l (`2026-12-30`, `SEMULITH-AV-0014`):

- [x] **ROOT CAUSE (the issue)** — the two-wire interface of the ATmega328P had no model: `git ls-files crates/semulith-board/src/atmega328p_twi.rs` named no file.
- [x] **FIX** — `profiles/atmega328p-twi-lab-v0/`, `docs/models/atmega328p-twi-lab-v0/`, `crates/semulith-board/src/atmega328p_twi.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 820 passed; 0 failed`, with the 31 expected steps and 108 checks; `python3 -B target/avr/devices/lines.py twi atmega328p_twi` → 235 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 820 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-AVR.2` slice m (`2026-12-30`, `SEMULITH-AV-0015`):

- [x] **ROOT CAUSE (the issue)** — the comparator of the ATmega328P had no model: `git ls-files crates/semulith-board/src/atmega328p_comparator.rs` named no file.
- [x] **FIX** — `profiles/atmega328p-comparator-lab-v0/`, `docs/models/atmega328p-comparator-lab-v0/`, `crates/semulith-board/src/atmega328p_comparator.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 826 passed; 0 failed`, with the 10 expected steps and 40 checks; `python3 -B target/avr/devices/lines.py comparator atmega328p_comparator` → 59 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 826 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-AVR.2` slice n (`2026-12-30`, `SEMULITH-AV-0016`):

- [x] **ROOT CAUSE (the issue)** — the converter of the ATmega328P had no model: `git ls-files crates/semulith-board/src/atmega328p_converter.rs` named no file.
- [x] **FIX** — `profiles/atmega328p-converter-lab-v0/`, `docs/models/atmega328p-converter-lab-v0/`, `crates/semulith-board/src/atmega328p_converter.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 834 passed; 0 failed`, with the 15 expected steps and 74 checks; `python3 -B target/avr/devices/lines.py converter atmega328p_converter` → 164 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 834 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-AVR.2` slice o (`2026-12-30`, `SEMULITH-AV-0017`):

- [x] **ROOT CAUSE (the issue)** — the program memory that writes itself of the ATmega328P had no model: `git ls-files crates/semulith-board/src/atmega328p_flash.rs` named no file.
- [x] **FIX** — `profiles/atmega328p-flash-lab-v0/`, `docs/models/atmega328p-flash-lab-v0/`, `crates/semulith-board/src/atmega328p_flash.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 843 passed; 0 failed`, with the 16 expected steps and 80 checks; `python3 -B target/avr/devices/lines.py flash atmega328p_flash` → 228 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 843 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-AVR.3` slice a (`2026-12-30`, `SEMULITH-AV-0018`):

- [x] **ROOT CAUSE (the issue)** — a processor and fifteen devices had models, and nothing put them together: `git ls-files crates/semulith-board/src/atmega328p.rs` named no file.
- [x] **FIX** — `crates/semulith-board/src/atmega328p.rs` with `bus.rs`, `pins.rs` and its tests; the engine says how many cycles pass before an access, and an owner can wake it; the crate depends on `semulith-avr`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board --lib` → `test result: ok. 918 passed; 0 failed`; `python3 -B target/avr/devices/lines.py ../chip atmega328p` → 715 changes of single lines, 29 refused by the compiler, 1 that change nothing, 684 noticed and 1 not: it changed a value that a reset need not set. That value is gone, and its line was changed again: 2 of 2 noticed, rc=0.
- [x] **NO REGRESSION** — the tests of the boards, the other chips and every device are among these (`cargo test -p semulith-board`), and `cargo test -p semulith-avr` → `test result: ok`.
- [x] **LOCKSTEP** — a decision record on what the data sheet leaves open, the architecture's table, the plan's chapter, the live documents. The chip has no dossier of its own yet: that is slice b.

`MCU-AVR.4` slice a (`2026-12-30`, `SEMULITH-AV-0019`):

- [x] **ROOT CAUSE (the issue)** — no board had an AVR: `git ls-files crates/semulith-board/src/uno.rs` named no file, and the command refused the name, `rc=2`.
- [x] **FIX** — `crates/semulith-board/src/uno.rs` and `light.rs`; `crates/semulith-verify/src/hex.rs` and `elf::parse_avr`; `crates/semulith-cli/src/board/uno.rs`, `--serial-rate`; `examples/uno/`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-cli --test board` → `test result: ok. 112 passed; 0 failed`; `cargo test -p semulith-board --lib` → `942 passed; 0 failed`; `cargo test -p semulith-verify --lib` → `332 passed; 0 failed`; 54 changed lines and 63 planted faults, all caught.
- [x] **NO REGRESSION** — the command's tests of the other boards are among these (`cargo test -p semulith-cli --test board`), and the Pico's hold after its terminal and light moved to modules of their own.
- [x] **LOCKSTEP** — the book's page "Boards with a microcontroller" with an example that was built and run, `README.md`, the plan's chapter, the toolbox, a decision record, the live documents. The board has no dossier yet: that is slice b.

`MCU-AVR.1` slice c (`2026-12-30`, `SEMULITH-AV-0020`):

- [x] **ROOT CAUSE (the issue)** — the processor had an engine and no dossier: `git ls-files profiles/avre-plus-lab-v0 docs/models/avre-plus-lab-v0` named no file.
- [x] **FIX** — `profiles/avre-plus-lab-v0/`, `docs/models/avre-plus-lab-v0/`, `crates/semulith-avr/src/guests.rs` with `guests/checks.rs`, `examples/avr_first_steps.rs` with `tests/page.rs`; the instruction set manual in the materials catalogue; the rows of the unit in the registers.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-avr` → `test result: ok. 61 passed; 0 failed`, with 373 steps and 110 checks; `python3 -B target/avr/unit/faults.py` → 45 planted mistakes, 45 caught.
- [x] **NO REGRESSION** — the engine is not changed: `git diff --stat` names no file of it but `lib.rs`, which has the test's module; 600 random programs do the same on QEMU, 0 differences, rc=0.
- [x] **LOCKSTEP** — the tree and its row, README, the architecture's table, the tool table, the list of models, the plan's chapter, the page "Boards with a microcontroller", live documents.

## Changelog

- `2026-12-30`: `.1` slice c (`SEMULITH-AV-0020`): the processor as a unit.
- `2026-12-30`: `.4` slice a (`SEMULITH-AV-0019`): the Arduino UNO R3 runs programs from the command.
- `2026-12-30`: `.3` slice a (`SEMULITH-AV-0018`): the ATmega328P as a machine.
- `2026-12-30`: `.2` slice o done (`SEMULITH-AV-0017`): the program memory that writes itself.
- `2026-12-30`: `.2` slice n done (`SEMULITH-AV-0016`): the converter.
- `2026-12-30`: `.2` slice m done (`SEMULITH-AV-0015`): the comparator.
- `2026-12-30`: `.2` slice l done (`SEMULITH-AV-0014`): the two-wire interface.
- `2026-12-30`: `.2` slice k done (`SEMULITH-AV-0013`): the SPI port.
- `2026-12-30`: `.2` slice j done (`SEMULITH-AV-0012`): the EEPROM.
- `2026-12-30`: `.2` slice i done (`SEMULITH-AV-0011`): the resets and the watchdog.
- `2026-12-30`: `.2` slice h done (`SEMULITH-AV-0010`): the clock and the ways to sleep.
- `2026-12-30`: `.2` slice g done (`SEMULITH-AV-0009`): the serial port.
- `2026-12-30`: `.2` slice f done (`SEMULITH-AV-0008`): timer 2.
- `2026-12-30`: `.2` slice e done (`SEMULITH-AV-0007`): timer 1, of 16 bits.
- `2026-12-30`: `.2` slice d done (`SEMULITH-AV-0006`): timer 0.
- `2026-12-30`: `.2` slice c done (`SEMULITH-AV-0005`): the prescaler of two timers.
- `2026-12-30`: `.2` slice b done (`SEMULITH-AV-0004`): the external interrupts.
- `2026-12-30`: `.2` slice a done (`SEMULITH-AV-0003`): the ports.
- `2026-12-30`: `.1` slice b (`SEMULITH-AV-0002`): programs as text, on a base that both assemblers share.
- `2026-12-30`: `.1` slice a (`SEMULITH-AV-0001`): the engine of the AVR.
- `2026-12-30`: opened, from the user's word of `2026-12-25`.
