# MCU-RP2350: Raspberry Pi's RP2350, its two RISC-V processors, and the Pico 2

## Metadata

- Tree ID: `MCU-RP2350`
- Status: `active`
- Roadmap lane: `ROADMAP.md`'s north star: model widely, microcontrollers among it
- Gate: none of its own yet
- Depends on: the engine for every RISC-V hart (`MCU-FE310.1`), the devices of the RP2040 (`MCU-RP2040.2`), the rules for boards (`BOARD-COMPOSE`)
- Unlocks: a second board on which small RISC-V systems can run; a chip whose program chooses its processor
- Created: `2026-12-31`
- Owner: repo-local workflow

## Goal

The user's word of `2026-12-25`: as many processors, microcontrollers and boards as possible, and boards that ARCHOGEN can
run on ([`decision_models-and-boards-before-the-console.md`](../decisions/decision_models-and-boards-before-the-console.md)).

The RP2350 is the microcontroller of the Raspberry Pi Pico 2. It has two Cortex-M33 and two Hazard3, a RISC-V processor of 32 bits whose design is open, and
520 KB of memory. A program is built for one kind of processor. The RISC-V side comes first: its engine exists, and many of the chip's devices are the
RP2040's, which have models.

## Non-Goals

- The two Cortex-M33, until Armv8-M has an engine (`ARM-ALL`).
- The security of the boot process: signatures, keys and the glitch detectors.
- The time that an instruction or an access takes on the real chip, and analogue behaviour.

## Acceptance Criteria

- The processor has a dossier and an engine, and is compared with a second model on programs of its own.
- Each device has its rules, a positive and a negative check for each rule, and planted faults that are all caught.
- A program that was built for the Pico 2's RISC-V side, not for this project, runs on the modelled board.

## Task Tree

- ID: `MCU-RP2350.1` — **the processor**
  Status: `active` (`2026-12-31`)
  Goal: the Hazard3 as the chip has it: its instructions, control registers, memory protection, interrupts, and its known faults.
  Acceptance: the core has a dossier, a book and an engine, and is compared with a second model on programs of its own.
  Slices: a the processor as a registered unit; b its interrupt controller Xh3irq with priorities, `msleep`, block and unblock, `pmpcfgm0`, and the
  breakpoints; c its times; d block and unblock, and the breakpoints; e the public architecture tests as a recorded campaign; f the gate's report.

  Slice a (`2026-12-31`, `SEMULITH-PT-0001`; evidence target/hazard3): **the processor as a registered unit**, `hazard3-lab-v0`: 147 instructions, 44 of them of 16 bits, the
  control registers of the data sheet, eight free and three fixed regions of protected memory, and the chip's errata E6 and E7.

  The engine is the one of the other two RISC-V processors. New in it are operators for bits and for lists of registers in the language of the
  definitions, six files of standard instructions for any hart of 32 bits, and six constants with which a hart says where it differs.

  38 guests have 2,966 steps. The second reading, `scripts/derive_hazard3_expectations.py`, shares its frame with the E31's, which is a base class now. Its
  records agree with the engine at every step, and with Sail and Spike where they can be this chip. 1,441 lines of the new instructions gave the same bytes as
  LLVM's assembler. 181 changes were made to the engine's new lines, one at a time: 125 are noticed by its tests, 44 change nothing, each with its reason in a list, and 12 do not compile.

  It found one mistake: the model asked for the second half of an instruction whose fetch it then refused.

  Slice b (`2026-12-31`, `SEMULITH-PT-0002`; evidence target/hazard3/b): **the core's own interrupt controller**, Xh3irq, with 52 lines and 16 priorities, and
  the registers `pmpcfgm0` and `msleep`.

  The controller is `crates/semulith-core/src/xh3irq.rs`. Its registers are windows into arrays, and the operand of the instruction that reads one chooses the
  window, so the whole instruction is one access there. `mip.MEIP` is what the controller says, and a hart without one compiles to what it was.

  Six new guests, 44 in all with 3,418 steps. No simulator that this project holds has these parts, so the second reading alone judges them. It and the engine
  agreed at every step at the first run. 266 changes were made to the engine's new lines, one at a time: 253 are noticed by its tests, 4 change nothing, each with its reason in a list, and 9 do not compile.

  The data sheet leaves two points open: which window a clear means, and which priority an update without an interrupt sets (`D-IRQ-WINDOW`, `D-IRQ-NONE`).

  Slice c (`2026-12-31`, `SEMULITH-PT-0020`; evidence target/hazard3/pace): **how many cycles the processor takes** (`crates/semulith-core/src/pace_hazard3.rs`), after the table of the data
  sheet (§3.8.7): jumps, divisions, the instructions for several registers, the cycle that an instruction waits for a value from the load before it, and the branch
  predictor, which remembers one branch. The data sheet works two examples out. A copy of ten bytes takes 52 cycles, and a loop of one short instruction takes three for each turn
  because the predictor overlooks it; the model gives the same.

  The table gives two numbers for a signed division, 18 or 19, "depending on sign correction"; the model takes 18. It has no number for `fence` and for the processor's own
  instructions; the model takes one cycle.

- ID: `MCU-RP2350.2` — **the devices**
  Status: `active` (`2026-12-31`)
  Goal: the devices of the chip. Those that the RP2040 has too are compared register by register first, and share the model where they are the same.
  Acceptance: as for the devices of the RP2040.
  Slice a (`2026-12-31`, `SEMULITH-PT-0003`; evidence target/hazard3/devices/resets): **`rp2350-resets-lab-v0`**, the reset controller, dossier, book and model
  (`crates/semulith-board/src/rp2350_resets.rs`). 17 rules, of which the data sheet leaves 7 open for a board, and 13 expected steps that were derived by hand from it.
  A census against the RP2040 came first: most devices of this chip are larger versions of the other one's, and the data sheet names the changes of each. The rules of the bus are
  the same, so `rp2040_bus` and its examinations serve both chips. This block has four parts more than the RP2040's and gives the others new bits, so it is a table of its own.
  The census (data sheet of 2025-07-29). **Larger versions of a device that has a model**: both oscillators (8.2, 8.3), the PLL (8.6), the clock generators (8.1), the resets and the
  power-on state machine (7.4, 7.5), the timers, of which there are two (12.8), the watchdog (12.9), the pads and the pin functions (9.2, with an isolation latch), the serial port, and
  the USB controller (12.7). **Larger versions of one that is open for both chips**: SPI, I2C, the converter, PWM, the DMA and the programmable pins. **New**: the tick generators (8.5),
  the two processors' own block with the RISC-V timer (3.1), the always-on timer and the power manager (12.10, 6.4), the flash interface and its cache (12.14, 4.4), the access control,
  the fuses, the random numbers, SHA-256 and the fast serial output. **The order**, by what a first program for the board needs: resets, clocks and ticks; pads, pin functions and the
  processors' block; timer 0, the serial port and the watchdog's registers; the flash as memory; then a boot program of the project for an image with the RISC-V start block (5.9.5).
  One sentence of the data sheet can be read as if the watchdog let a part go that it has reset. The register's own text says only that it resets it. The point stays open, as for the RP2040.
  Slice b (`2026-12-31`, `SEMULITH-PT-0004`; evidence target/hazard3/devices/ticks): **`rp2350-ticks-lab-v0`**, the tick generators, dossier, book and model
  (`crates/semulith-board/src/rp2350_ticks.rs`). 20 rules, of which the data sheet leaves 9 open for a board, and 13 expected steps that were derived by hand from it.
  In the RP2040 one such generator was a part of the watchdog. Here there are six, and all are stopped after a power-up. So a program that does not start them has timers that stand still.
  Choice worth naming: a write to `CYCLES` while a group runs begins a new interval. The data sheet says that a program has to stop the group first. Rejected: to let the old interval
  end, which would need a second length that no register shows.
  Slice c (`2026-12-31`, `SEMULITH-PT-0005`; evidence target/hazard3/devices/xosc): **`rp2350-xosc-lab-v0`**, the crystal oscillator, dossier, book and model
  (`crates/semulith-board/src/rp2350_xosc.rs`). 36 rules, of which the data sheet leaves 14 open for a board, and 22 expected steps that were derived by hand from it.
  It has the registers of the RP2040's and is another device: a code that is not known leaves the oscillator as it is, where the other chip starts it, and the counter reads only whether it
  runs. So it has a model of its own.
  Choice worth naming: the two fields of `CTRL` read what was written, valid or not. The data sheet does not say it. The maker's library, which the data sheet prints, writes 0 to the switch
  and then sets the bits of the code in it. It would fail if the field still held the code before. Rejected: to read what is in effect.
  Slice d (`2026-12-31`, `SEMULITH-PT-0006`; evidence target/hazard3/devices/pll): **`rp2350-pll-lab-v0`**, the PLL, dossier, book and model
  (`crates/semulith-board/src/rp2350_pll.rs`). 30 rules, of which the data sheet leaves 14 open for a board, and 23 expected steps that were derived by hand from it.
  Made from the RP2040's, whose four registers it has. New is the interrupt for a lost lock. The data sheet gives it one sentence, so four of the rules about it are open.
  Choice worth naming: only the moment counts in which a lock is lost, so a PLL that has not locked yet has set no flag. Rejected: a flag that is set as long as there is no lock. It would
  stand after every power-up, where the table has 0.
  The section, its figure and the maker's program give 750 MHz as the lowest frequency of the oscillator, and the text above the register 400. The model takes 750.
  Slice e (`2026-12-31`, `SEMULITH-PT-0007`; evidence target/hazard3/devices/clocks): **`rp2350-clocks-lab-v0`**, the clock generators, dossier, book and model
  (`crates/semulith-board/src/rp2350_clocks.rs`). 56 rules, of which the data sheet leaves 26 open for a board, and 27 expected steps that were derived by hand from it.
  Made from the RP2040's. A clock for the fast serial output replaces that of the date, a divisor has its whole number eight bits higher and may lie between 1 and 2, and `ENABLED` shows
  whether a clock runs. After a reset the system clock runs from the ring oscillator: that is so in the revisions A3 and A4 of the chip, whose tables the data sheet has.
  Choice worth naming: `SELECTED` of the system clock reads 2 after a reset, as `SRC` says. The table has 1, the value that fitted the revision A2. A program that waits for its own choice
  works with both. Rejected: to follow the table, by which the register would name a source that is not at the output.
  Slice f (`2026-12-31`, `SEMULITH-PT-0008`; evidence target/hazard3/devices/pads): **`rp2350-pads-lab-v0`**, the pads, dossier, book and model
  (`crates/semulith-board/src/rp2350_pads.rs`). 30 rules, of which the data sheet leaves 8 open for a board, and 20 expected steps that were derived by hand from it.
  Made from the RP2040's. New is a latch in front of each pad: while `ISO` is set, the pad stays as it was. It is set after a power-up, and the inputs of the pins are off then, so a
  program for the RP2040 that never writes the pads reads 0 for ever on this chip.
  Choice worth naming: the revision A2 has the fault RP2350-E9, by which a pull-down does not work while the input is on. The model is that of A3 and A4, as for the clocks, and the book
  warns of it. Rejected for now: both revisions in one model. It would be a second start for this block and for the clocks, and is worth a slice when a board has the revision A2.
  Slice g (`2026-12-31`, `SEMULITH-PT-0009`; evidence target/hazard3/devices/io): **`rp2350-io-lab-v0`**, the pin functions, dossier, book and model
  (`crates/semulith-board/src/rp2350_io.rs`). 32 rules, of which the data sheet leaves 10 open for a board, and 69 expected steps that were derived by hand from it.
  Made from the RP2040's. The clocks and the power signals of USB have moved by one function, because a third programmable block has taken a place, and two fields of the control have moved
  by two and by four bits. New are summaries, with one bit for each pin that interrupts.
  The text of Table 645 that comes out of the document has two columns out of step on its first page. The first 23 rows are therefore copied from a picture of the page, and all 56 rows
  agree with the maker's register description, which the text did not.
  Choice worth naming: every pin is on the secure side, as after a reset. Rejected: a guess how the interrupts are split once pins are handed over. The data sheet speaks of an array of
  enables for each of twelve lines, and its map has six.
  Slice h (`2026-12-31`, `SEMULITH-PT-0010`; evidence target/hazard3/devices/sio): **`rp2350-sio-lab-v0`**, the processors' own block, dossier, book and model
  (`crates/semulith-board/src/rp2350_sio.rs`). 72 rules, of which the data sheet leaves 16 open for a board, and 31 expected steps of which 22 were derived by hand from it and nine are programs that it prints with their results.
  Two thirds are the RP2040's: pins, locks, mailboxes and interpolators. Gone is the divider. New are the bells, the software interrupts, the timer of the RISC-V standard, and the split
  into a secure side and another. The interpolators of the first Pico's model serve both chips, with one switch for lanes that turn.
  The data sheet contradicts itself three times. A mailbox has four words in the text and the figure and eight in the table: four. A lane shifts in the text and turns in the tables: an
  open rule, and the model turns. Any write clears the flags of a mailbox in the text, and a 1 in the table: an open rule, as for the RP2040.
  The erratum RP2350-E2 is in the revisions A3 and A4 too, so the model has it: a write above the locks releases one.
  Not modelled is the encoder for a video signal. The data sheet leaves its method to the DVI standard, revision 1.0, which is not in the materials (REQ-D-SIO2-ENCODER).
  Slice i (`2026-12-31`, `SEMULITH-PT-0011`; evidence target/hazard3/devices/timer): **`rp2350-timer-lab-v0`**, the timers, dossier, book and model
  (`crates/semulith-board/src/rp2350_timer.rs`). 37 rules, of which the data sheet leaves 13 open for a board, and 19 expected steps that were derived by hand from it.
  The chip has two of these blocks. The RP2040's timer is inside as the same code, so its faults were planted again. New are the choice between ticks and cycles, and a lock that only a
  reset opens. The data sheet has one sentence about the lock: two open rules. Choice worth naming: it holds for every register, so an alarm that fires in a locked timer interrupts for
  ever. Rejected: a lock for the time alone, which the words "write access to timer" do not carry.
  A trap for programs of the first Pico: the four registers of the interrupts stand 8 bytes further, and what cleared an interrupt there locks the timer here.
  Slice j (`2026-12-31`, `SEMULITH-PT-0012`; evidence target/hazard3/devices/watchdog): **`rp2350-watchdog-lab-v0`**, the watchdog, dossier, book and model
  (`crates/semulith-board/src/rp2350_watchdog.rs`). 27 rules, of which the data sheet leaves 9 open for a board, and 9 expected steps that were derived by hand from it.
  Made from the RP2040's. Gone is the tick generator, which is a block of its own here, and the erratum by which a tick takes two from the counter. New is how far a reset reaches: parts of
  the chip as before, or all of it, and then the scratch registers are lost too. A debugger that resets a processor clears the reason.
  Two rules about the block after its own reset are open. Choices worth naming: after a smaller reset `CTRL` is as after a power-up, as for the RP2040, because a watchdog that stays
  enabled with a counter of 0 would reset for ever; after a reset of the whole chip the reason is 0, as section 7.3.2 says by the word.
  A trap for programs of the first Pico: they load twice the time.
  Slice k (`2026-12-31`, `SEMULITH-PT-0013`; evidence target/hazard3/devices/bootram): **`rp2350-bootram-lab-v0`**, the boot RAM, dossier, book and model
  (`crates/semulith-board/src/rp2350_bootram.rs`). 20 rules, of which the data sheet leaves 8 open for a board, and 11 expected steps that were derived by hand from it.
  New in this chip. The start code of the maker's library frees its locks before `main`, so no program starts without it.
  Choice worth naming: a narrow write to the memory changes only its own bytes. The data sheet says of most registers that they take every write as a whole one, and nothing of this memory;
  the ROM has its first stack there, which such a memory could not hold. It is an open rule.
  A trap: the status of these locks has a 1 for a free one, and that of the other 32 locks of the chip has a 1 for a taken one.
  That only the secure side reaches the block, and that no program runs from it, the chip has to see to.
  Slice l (`2026-12-31`, `SEMULITH-PT-0014`; evidence target/hazard3/devices/psm): **`rp2350-psm-lab-v0`**, the power-on machine, dossier, book and model
  (`crates/semulith-board/src/rp2350_psm.rs`). 26 rules, of which the data sheet leaves 9 open for a board, and 19 expected steps that were derived by hand from it.
  Made from the RP2040's. There are 25 parts instead of 17, every bit has another meaning, the reset controller comes before the clock generators, and `FRCE_ON` does nothing in a chip that
  is sold. The order of the memories is in the figure alone, whose arrows turn at the end of each row; it is the order of the bits.
  A finding about the maker's library: for the watchdog it selects all parts but the two oscillators, as for the first Pico, and its comment says that these go on. The first part of the sequence is
  new and is selected, and table 490 says that this bit alone runs the full sequence, so both oscillators start again as well. The model follows the data sheet.
  Whether a part that a program forces into reset leaves it by itself is an open rule; in the model it stays until the bit is cleared.
  Slice m (`2026-12-31`, `SEMULITH-PT-0015`; evidence target/hazard3/devices/rosc): **`rp2350-rosc-lab-v0`**, the ring oscillator, dossier, book and model
  (`crates/semulith-board/src/rp2350_rosc.rs`). 48 rules, of which the data sheet leaves 23 open for a board, and 16 expected steps that were derived by hand from it.
  Made from the RP2040's. New are random drives for the first two stages, a register that gives them a beginning, a divider of seven bits with another password, and a counter of sixteen bits.
  The data sheet contradicts itself twice. Table 604 lets the shorter ranges keep the last stages of the ring, as in the RP2040, and the register lets them keep the first ones; section 8.3.6 says that
  the first two are always in the ring, so the contract follows the register. And after a reset the divider is 8 by the section and by what it tells of the ROM, but 32 by the register: an open rule, and 8 in the model.
  The maker's register description has 256 for the largest divider where the data sheet has 128. The contract follows the data sheet.
  The laboratory's curve for the drive is another one than for the RP2040: a stage of the quadruple drive has a quarter of the delay. Two such stages of eight make the clock 23 percent faster, and the
  data sheet says up to 22 for the random drives. In the model a random drive has the mean of its settings, so that the clock is steady.
  Slice n (`2026-12-31`, `SEMULITH-PT-0016`; evidence target/hazard3/devices/qmi): **`rp2350-qmi-lab-v0`**, the flash interface, dossier, book and model
  (`crates/semulith-board/src/rp2350_qmi.rs`). 56 rules, of which the data sheet leaves 15 open for a board, and 18 expected steps that were derived by hand from it.
  Written anew: the RP2040 has a part of Synopsys in this place, and nothing of it is left. A read of a window is a transfer of five parts, each over one, two or four lines; the next read may go on
  without a command; eight registers translate addresses; and a program can send commands itself, byte by byte.
  The first reading of the double rate was wrong: address and data take the time that they take without it, but the command and the pause take twice as long, because they use one edge alone.
  Left open by the data sheet: how many pieces the two queues take (the model has four), how long the bus waits beside the clocks of a transfer, whether the addresses of the window or those of the
  memory have to follow each other, and what the direct mode does with a transfer that waits. The table has 0 for both flags of an empty queue after a reset, though both queues are empty then.
  The times of the pins within a transfer are held and do nothing, because the lines of the model have no length.
  Slice o (`2026-12-31`, `SEMULITH-PT-0017`; evidence target/hazard3/devices/xip): **`rp2350-xip-lab-v0`**, the cache of the external memories, dossier, book and model
  (`crates/semulith-board/src/rp2350_xip.rs`). 68 rules, of which the data sheet leaves 19 open for a board, and 20 expected steps that were derived by hand from it.
  Written anew: the RP2040's cache holds only what was read. Here a line can be written and goes to its memory later, a program cares for the lines through a window of its own, and a pinned line is
  a memory of the chip.
  The model has the chip's fault RP2350-E11, because every revision has it: a clean by set and way gives a changed line the address of the maintenance access.
  Left open by the data sheet: by which sequence a line gives way, whether a hit waits while another access is at the memory, whether maintenance works while the cache is off, and what a stream
  without an answer does.
  A line that such a clean has moved behind both memories, and that is written there, has no memory to go to. The model refuses the access that would write it back.
  Slice p (`2026-12-31`, `SEMULITH-PT-0018`; evidence target/hazard3/devices/sys): **`rp2350-sys-lab-v0`**, the identity and the settings, dossier, book and model
  (`crates/semulith-board/src/rp2350_sys.rs`). 27 rules, of which the data sheet leaves 10 open for a board, and 7 expected steps that were derived by hand from it.
  The masks of the interrupt that cannot be masked have moved into the Arm processors, so nothing of them is here. The register of TBMAN is the RP2040's, and so is its model.
  The data sheet says three things about PLATFORM of SYSINFO: that it always reads 1, that it is always ASIC, and that ASIC is bit 1. The model reads 1, as the RP2040's does.

- ID: `MCU-RP2350.3` — **the chip, composed**
  Status: `active` (`2026-12-31`)
  Goal: both processors and the devices on the chip's own address map, with its boot memory and its reset.
  Acceptance: programs run from the reset on, on one core and on two.
  Slices: a programs as text, for the first program of the chip; b the chip; c that first program, with the table of functions of the boot ROM; d what the chip is made of as data.

  Slice a (`2026-12-31`, `SEMULITH-PT-0019`; evidence target/hazard3/text): **RISC-V programs as text**. `crates/semulith-core/src/asm.rs` is an assembler for every RISC-V processor of 32 bits
  that the project has, on the base that those for Arm and for the AVR share. It takes the instructions, their fields and the names of the registers from the definition of the
  processor, so there is no second table of encodings, and it refuses what the processor does not have. It knows the short names of the manual, and `li`, `la`, `call` and `tail`.
  The instructions of two bytes have no text.

  Two others say whether it is right. LLVM's assembler made the same of 40,800 instructions and of a whole program. And the project's other assembler, in Python,
  with which the test programs are made, gives the same words for all of them; a test reads their texts at every commit.

  Slice b (`2026-12-31`, `SEMULITH-PT-0021`; evidence target/hazard3/chip): **the RP2350 as a machine** (`crates/semulith-board/src/rp2350.rs`). Two Hazard3 processors and
  seventeen kinds of devices stand on the address map of the data sheet, with their interrupt lines, their clocks and the pins. When power comes, the ring oscillator and the
  power-on state machine bring the chip to its first instruction, and every reset goes back exactly as far as it does there.

  The tests are programs, written as text. They start the crystal and the PLL and run at 150 MHz, send at the serial port, take the latch off a pad before they drive a pin,
  read the flash memory through the cache and past it, take a timer's interrupt through the processor's own controller, start the second processor, and let the watchdog begin anew.
  Others reach the devices over the bus without a program: each device at its place, each reset, each clock's gate, each interrupt's number, and each pin.

  What the data sheet leaves open for the whole, and what the chip does not have yet, is in
  [`decision_what-the-rp2350-leaves-open.md`](../decisions/decision_what-the-rp2350-leaves-open.md). The Cortex-M33 processors, which can take the same places, are not modelled.

  Slice c (`2026-12-31`, `SEMULITH-PT-0022`; evidence target/hazard3/rom): **the boot program** (`crates/semulith-board/src/rp2350/rom.s`), written from the data sheet
  as text for the project's own assembler. The one in the real chip is not copied into the project; who has one can give it to the chip instead.

  It goes on where a program told it to through the watchdog, and otherwise looks for a program in the first 4 KiB of the flash memory, in the sixteen ways to read that the data sheet
  lists. It follows the headers of a program with their items and their loop, and enters at the first address or where the header says. It takes the second processor to
  where the first one sends it, and until then lets it sleep. A button that pulls the line which selects the flash memory, BOOTSEL on a board, ends the search before it begins. A program finds seven functions through the table for RISC-V: `SR`, `FC`, `RA`, `XM`, `IF`, `CX` and `RB`, and with `XF` what sets the way
  to read the flash memory again. Of several programs in one file it takes the last one for these processors, as the data sheet has it.

  Not here: signatures, partitions, load maps, the memory that is written once, the power manager's words, the drive on USB, and the functions that write the flash
  memory. Without a program it stops at a place with the name `usb`, and with one for the Arm processors at `arm`.

- ID: `MCU-RP2350.4` — **the board**
  Status: `active` (`2026-12-31`)
  Goal: the Raspberry Pi Pico 2: the chip, its flash memory, its crystal, its light and its button.
  Acceptance: the board's schematics give every connection, and its definition keeps the rules.

  Slices: a one run for all boards with a microcontroller; b the board as a machine and its command; c its description, judged by rules, with a dossier and a book.

  Slice a (`2026-12-31`, `SEMULITH-PT-0023`; evidence target/hazard3/shared): **one run for all boards with a microcontroller**. The command for each of the four boards had its own copy of the same
  things: who types and what the console shows, the count of the steps, the address at which a run stops, and the order of the report. They are in `crates/semulith-cli/src/board/micro.rs` now, once, and
  a board only says what is its own: how a file gets into it, what a step is, when a program has ended or crashed, and what there is to say about it. The four files went from 1,437 lines to 1,181,
  and 188 are shared. What the command does and says is the same: none of its tests was changed.

  Slice b (`2026-12-31`, `SEMULITH-PT-0024`; evidence target/hazard3/board): **a program for the Raspberry Pi Pico 2 runs from the command**: `semulith board run program.elf --board pico-2-lab-v0`.
  The board's data sheet gives what is around the chip: a crystal of 12 MHz, a flash memory of 4 MiB, a light at pin 25, a button at the line that selects the flash memory, and two pins of the
  supply. All but the size of the memory is as on the first Pico, so both boards have it from one place, `pico/outside.rs`, with the terminal at the pins 0 and 1.

  **Nothing starts a program but the board itself**, as on the first Pico. The command writes the file into the flash memory and switches the power on, and the boot program looks for a header in the first 4 KiB.
  A file for the Arm processors is refused with a word on how the maker's tools make one for the others. With such a header in a file for these processors, or with none, the run says so.

  **When has a program crashed?** The processor does not lock up like an Arm one: an exception in a handler begins that handler again. So a program has crashed when its handler stays where it is, or when the
  same exception comes there again. The programs of the maker's library end at a breakpoint, and the report says that too.

  Choices worth naming: a processor that sleeps has no turn, so a wait of a third of a second takes thousands of steps and not millions. Rejected: the boot program's drive on USB as an end with an error; it is
  what a real board does when it finds nothing, and the report names it.
  **A program with the maker's library runs on it** (pico-sdk 2.1.1, built here with clang; `sdk.log`): its start-up brings the chip to 150 MHz, and its `printf`, its mailbox and lock between the two
  processors, its alarms and its repeating timer do what they promise. One thing stands in the way: that start-up looks at the USB block in every program, and USB has no model yet, so the program was built with
  the library's own switch `PICO_RUNTIME_SKIP_INIT_USB_POWER_DOWN=1`. The USB block is the next device of this chip.

  Not in it: the Arm processors, USB and snapshots. The data sheet of the flash memory is asked for (`REQ-FLASH-W25Q32RV`);
  until it is here, the memory has the commands of its family.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `MCU-RP2350.1` | `active` | slice d: `h3.block` and `h3.unblock`, the breakpoints; done: a to c |
| 2 | `MCU-RP2350.2` | `active` | slice q: the USB controller; done: the reset controller, the tick generators, the crystal oscillator, the PLL, the clock generators, the pads, the pin functions, the processors' own block, the timers, the watchdog, the boot RAM, the power-on machine, the ring oscillator, the flash interface, the cache of the external memories, the identity and the settings |
| 3 | `MCU-RP2350.3` | `active` | slice d: what the chip is made of as data; done: programs as text, the chip, the boot program |
| 4 | `MCU-RP2350.4` | `active` | slice c: its description, judged by rules; done: one run for all boards with a microcontroller, the board as a machine and its command |

## Decisions

- `2026-12-31`: [a chip's known faults are part of its model](../decisions/decision_a-chips-known-faults-are-its-model.md).

## Open Questions

- The program in the chip's boot memory is public, and its licence has to be read before it is used. Until then a program can be placed into the memory
  directly.

## Blockers

- None.

## Verification Log

| Date | Leaf | What ran | Result |
| --- | --- | --- | --- |
| `2026-12-31` | `MCU-RP2350.1` a | the guests on the engine, on Sail and on Spike; the crate's tests; changed lines | 38 guests, 2,966 steps, 0 findings; 2,454 tests pass |
| `2026-12-31` | `MCU-RP2350.1` b | the guests on the engine; the crate's tests; changed lines | 44 guests, 3,418 steps, 0 findings; 2,475 tests pass |
| `2026-12-31` | `MCU-RP2350.2` a | the tests, checks and planted faults of the reset controller | 1234 tests pass; 30 of 30 faults caught |
| `2026-12-31` | `MCU-RP2350.2` b | the tests, checks and planted faults of the tick generators | 1242 tests pass; 37 of 37 faults caught |
| `2026-12-31` | `MCU-RP2350.2` c | the tests, checks and planted faults of the crystal oscillator | 1249 tests pass; 84 of 84 faults caught |
| `2026-12-31` | `MCU-RP2350.2` d | the tests, checks and planted faults of the PLL | 1257 tests pass; 94 of 94 faults caught |
| `2026-12-31` | `MCU-RP2350.2` e | the tests, checks and planted faults of the clock generators | 1268 tests pass; 165 of 165 faults caught |
| `2026-12-31` | `MCU-RP2350.2` f | the tests, checks and planted faults of the pads | 1279 tests pass; 71 of 71 faults caught |
| `2026-12-31` | `MCU-RP2350.2` g | the tests, checks and planted faults of the pin functions | 1289 tests pass; 94 of 94 faults caught |
| `2026-12-31` | `MCU-RP2350.2` h | the tests, checks and planted faults of the processors' own block | 1301 tests pass; 146 of 146 faults caught |
| `2026-12-31` | `MCU-RP2350.2` i | the tests, checks and planted faults of the timers | 1315 tests pass; 97 of 97 faults caught |
| `2026-12-31` | `MCU-RP2350.2` j | the tests, checks and planted faults of the watchdog | 1323 tests pass; 48 of 48 faults caught |
| `2026-12-31` | `MCU-RP2350.2` k | the tests, checks and planted faults of the boot RAM | 1342 tests pass; 30 of 30 faults caught |
| `2026-12-31` | `MCU-RP2350.2` l | the tests, checks and planted faults of the power-on machine | 1349 tests pass; 61 of 61 faults caught |
| `2026-12-31` | `MCU-RP2350.2` m | the tests, checks and planted faults of the ring oscillator | 1358 tests pass; 114 of 114 faults caught |
| `2026-12-31` | `MCU-RP2350.2` n | the tests, checks and planted faults of the flash interface | 1355 tests pass; 143 of 143 faults caught |
| `2026-12-31` | `MCU-RP2350.2` o | the tests, checks and planted faults of the cache of the external memories | 1368 tests pass; 122 of 122 faults caught |
| `2026-12-31` | `MCU-RP2350.2` p | the tests, checks and planted faults of the identity and the settings | 1376 tests pass; 51 of 51 faults caught |
| `2026-12-31` | `MCU-RP2350.3` a | the assembler's tests; the text of the instructions to LLVM's assembler; every line of the assembler changed in turn | 292 tests pass; 40,800 instructions the same as LLVM's, 0 different; 188 of 188 changes noticed |
| `2026-12-31` | `MCU-RP2350.1` c | the examples and the table of the data sheet; every line changed in turn | 311 tests pass, 8 of them for the times; 121 of 121 changes noticed |
| `2026-12-31` | `MCU-RP2350.3` b | programs on the chip, written as text; every line of the chip changed in turn | 1440 tests pass, 50 of them the chip's own; 589 of 589 changes noticed |
| `2026-12-31` | `MCU-RP2350.3` c | programs that the boot program finds, enters and serves; each of its lines left out or changed in turn | 1464 tests pass, 24 of them the boot program's own; 524 of 524 changes noticed |
| `2026-12-31` | `MCU-RP2350.4` a | the command's tests, unchanged; planted faults in the shared part | 134 and 32 tests pass; 18 of 18 faults caught |
| `2026-12-31` | `MCU-RP2350.4` b | the board's and the command's tests; every line of the board changed in turn; planted faults in the command; the example in C; a program with the maker's library | 1472 and 145 tests pass; 54 of 54 changes and 23 of 23 faults noticed; the example greets, answers and ends; the program with the library does what it promises |

## Commit Log

| Leaf | Commit | What it carries |
| --- | --- | --- |
| `MCU-RP2350.1` a | `SEMULITH-PT-0001` | the unit `hazard3-lab-v0`, its definition, dossier, book, guests and second reading |
| `MCU-RP2350.1` b | `SEMULITH-PT-0002` | `xh3irq.rs`, the form `interrupt_controller` of `csr-others.sexp`, six guests, the second reading's controller, the unit's records and book |
| `MCU-RP2350.2` a | `SEMULITH-PT-0003` | the reset controller |
| `MCU-RP2350.2` b | `SEMULITH-PT-0004` | the tick generators |
| `MCU-RP2350.2` c | `SEMULITH-PT-0005` | the crystal oscillator |
| `MCU-RP2350.2` d | `SEMULITH-PT-0006` | the PLL |
| `MCU-RP2350.2` e | `SEMULITH-PT-0007` | the clock generators |
| `MCU-RP2350.2` f | `SEMULITH-PT-0008` | the pads |
| `MCU-RP2350.2` g | `SEMULITH-PT-0009` | the pin functions |
| `MCU-RP2350.2` h | `SEMULITH-PT-0010` | the processors' own block |
| `MCU-RP2350.2` i | `SEMULITH-PT-0011` | the timers |
| `MCU-RP2350.2` j | `SEMULITH-PT-0012` | the watchdog |
| `MCU-RP2350.2` k | `SEMULITH-PT-0013` | the boot RAM |
| `MCU-RP2350.2` l | `SEMULITH-PT-0014` | the power-on machine |
| `MCU-RP2350.2` m | `SEMULITH-PT-0015` | the ring oscillator |
| `MCU-RP2350.2` n | `SEMULITH-PT-0016` | the flash interface |
| `MCU-RP2350.2` o | `SEMULITH-PT-0017` | the cache of the external memories |
| `MCU-RP2350.2` p | `SEMULITH-PT-0018` | the identity and the settings |
| `MCU-RP2350.3` a | `SEMULITH-PT-0019` | the assembler for RISC-V and its two comparisons |
| `MCU-RP2350.1` c | `SEMULITH-PT-0020` | `pace_hazard3.rs`: the times |
| `MCU-RP2350.3` b | `SEMULITH-PT-0021` | `rp2350.rs`: the chip |
| `MCU-RP2350.3` c | `SEMULITH-PT-0022` | `rp2350/rom.s`: the boot program |
| `MCU-RP2350.4` a | `SEMULITH-PT-0023` | `board/micro.rs`: one run for four boards |
| `MCU-RP2350.4` b | `SEMULITH-PT-0024` | `pico-2-lab-v0`: `pico2.rs`, and `semulith board run --board pico-2-lab-v0` |

## Acceptance Checklist (filled per leaf at execution time)

`MCU-RP2350.1` slice a (`2026-12-31`, `SEMULITH-PT-0001`):

- [x] **ROOT CAUSE (the issue)** — the RP2350's RISC-V processor had no model: `git ls-files profiles | grep -c hazard3` → `0`.
- [x] **FIX** — `profiles/hazard3-lab-v0/`, `definitions/riscv/rv32-zba` to `rv32-zcmp`, `definitions/hazard3/`, the operators in `scripts/gen_definition.py` and `crates/semulith-core/src/bits.rs`, `impl Hart for Hazard3`, `scripts/derive_hazard3_expectations.py`, `scripts/run_hazard3_smoke.py`, `--profile hazard3-lab-v0`.
- [x] **ADDRESSED (verified)** — `python3 -B scripts/run_hazard3_smoke.py` → `38 guest(s), 0 finding(s)`; `cargo test --workspace` → `test result: ok` from each of 36 test programs, 2,454 passed; 0 failed.
- [x] **NO REGRESSION** — `python3 -B scripts/run_e31_smoke.py` → `30 guest(s), 0 finding(s)`; `python3 -B scripts/derive_e31_expectations.py --check` rc=0: the E31's records are what they were after its author became a base class.
- [x] **LOCKSTEP** — the tree and its row, a decision, the ownership map, the toolbox, the models' list, the plan's chapter, the unit's book, live documents.

`MCU-RP2350.1` slice b (`2026-12-31`, `SEMULITH-PT-0002`):

- [x] **ROOT CAUSE (the issue)** — a program with interrupts of the RP2350 stopped at its first access to `meiea`: `git show HEAD:profiles/hazard3-lab-v0/guests/csr-absent.s | grep -c 0xbe` → `3`, each an illegal instruction.
- [x] **FIX** — `crates/semulith-core/src/xh3irq.rs`, its hooks in `privilege.rs`, `interrupts.rs` and `exec_rv64gc.rs`, `pmp.rs`, `Inputs::external_lines`, `scripts/gen_state.py`, `schema/csr-others.sexp`, `scripts/derive_hazard3_expectations.py`, six guests.
- [x] **ADDRESSED (verified)** — `python3 -B scripts/run_hazard3_smoke.py` → `44 guest(s), 0 finding(s)`; `cargo test --workspace` → `test result: ok` from each of 36 test programs, 2,475 passed; 0 failed.
- [x] **NO REGRESSION** — `python3 -B scripts/run_e31_smoke.py` → `30 guest(s), 0 finding(s)`; `python3 -B scripts/derive_e31_expectations.py --check` rc=0.
- [x] **LOCKSTEP** — the tree and its row, the models' list, the plan's chapter, the unit's dossier and book, live documents.

`MCU-RP2350.2` slice a (`2026-12-31`, `SEMULITH-PT-0003`):

- [x] **ROOT CAUSE (the issue)** — the reset controller of the RP2350 had no model: `git ls-files crates/semulith-board/src/rp2350_resets.rs` named no file.
- [x] **FIX** — `profiles/rp2350-resets-lab-v0/`, `docs/models/rp2350-resets-lab-v0/`, `crates/semulith-board/src/rp2350_resets.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`; `scripts/check_citations.py` accepts a unit whose only source is a data sheet, which it had called an empty list (two self-tests).
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 1234 passed; 0 failed`, with the 13 expected steps and 34 checks; `python3 -B target/hazard3/devices/mutate.py resets rp2350_resets` → 30 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 1234 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2350.2` slice b (`2026-12-31`, `SEMULITH-PT-0004`):

- [x] **ROOT CAUSE (the issue)** — the tick generators of the RP2350 had no model: `git ls-files crates/semulith-board/src/rp2350_ticks.rs` named no file.
- [x] **FIX** — `profiles/rp2350-ticks-lab-v0/`, `docs/models/rp2350-ticks-lab-v0/`, `crates/semulith-board/src/rp2350_ticks.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 1242 passed; 0 failed`, with the 13 expected steps and 40 checks; `python3 -B target/hazard3/devices/mutate.py ticks rp2350_ticks` → 37 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 1242 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2350.2` slice c (`2026-12-31`, `SEMULITH-PT-0005`):

- [x] **ROOT CAUSE (the issue)** — the crystal oscillator of the RP2350 had no model: `git ls-files crates/semulith-board/src/rp2350_xosc.rs` named no file.
- [x] **FIX** — `profiles/rp2350-xosc-lab-v0/`, `docs/models/rp2350-xosc-lab-v0/`, `crates/semulith-board/src/rp2350_xosc.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 1249 passed; 0 failed`, with the 22 expected steps and 72 checks; `python3 -B target/hazard3/devices/mutate.py xosc rp2350_xosc` → 84 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 1249 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2350.2` slice d (`2026-12-31`, `SEMULITH-PT-0006`):

- [x] **ROOT CAUSE (the issue)** — the PLL of the RP2350 had no model: `git ls-files crates/semulith-board/src/rp2350_pll.rs` named no file.
- [x] **FIX** — `profiles/rp2350-pll-lab-v0/`, `docs/models/rp2350-pll-lab-v0/`, `crates/semulith-board/src/rp2350_pll.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 1257 passed; 0 failed`, with the 23 expected steps and 60 checks; `python3 -B target/hazard3/devices/mutate.py pll rp2350_pll` → 94 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 1257 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2350.2` slice e (`2026-12-31`, `SEMULITH-PT-0007`):

- [x] **ROOT CAUSE (the issue)** — the clock generators of the RP2350 had no model: `git ls-files crates/semulith-board/src/rp2350_clocks.rs` named no file.
- [x] **FIX** — `profiles/rp2350-clocks-lab-v0/`, `docs/models/rp2350-clocks-lab-v0/`, `crates/semulith-board/src/rp2350_clocks.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 1268 passed; 0 failed`, with the 27 expected steps and 112 checks; `python3 -B target/hazard3/devices/mutate.py clocks rp2350_clocks` → 165 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 1268 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2350.2` slice f (`2026-12-31`, `SEMULITH-PT-0008`):

- [x] **ROOT CAUSE (the issue)** — the pads of the RP2350 had no model: `git ls-files crates/semulith-board/src/rp2350_pads.rs` named no file.
- [x] **FIX** — `profiles/rp2350-pads-lab-v0/`, `docs/models/rp2350-pads-lab-v0/`, `crates/semulith-board/src/rp2350_pads.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 1279 passed; 0 failed`, with the 20 expected steps and 60 checks; `python3 -B target/hazard3/devices/mutate.py pads rp2350_pads` → 71 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 1279 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2350.2` slice g (`2026-12-31`, `SEMULITH-PT-0009`):

- [x] **ROOT CAUSE (the issue)** — the pin functions of the RP2350 had no model: `git ls-files crates/semulith-board/src/rp2350_io.rs` named no file.
- [x] **FIX** — `profiles/rp2350-io-lab-v0/`, `docs/models/rp2350-io-lab-v0/`, `crates/semulith-board/src/rp2350_io.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 1289 passed; 0 failed`, with the 69 expected steps and 64 checks; `python3 -B target/hazard3/devices/mutate.py io rp2350_io` → 94 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 1289 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2350.2` slice h (`2026-12-31`, `SEMULITH-PT-0010`):

- [x] **ROOT CAUSE (the issue)** — the processors' own block of the RP2350 had no model: `git ls-files crates/semulith-board/src/rp2350_sio.rs` named no file.
- [x] **FIX** — `profiles/rp2350-sio-lab-v0/`, `docs/models/rp2350-sio-lab-v0/`, `crates/semulith-board/src/rp2350_sio.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`; the interpolators are those of the RP2040 (`rp2040_sio/interpolator.rs`), whose lanes can turn now.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 1301 passed; 0 failed`, with the 31 expected steps and 144 checks; `python3 -B target/hazard3/devices/mutate.py sio rp2350_sio` → 146 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 1301 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2350.2` slice i (`2026-12-31`, `SEMULITH-PT-0011`):

- [x] **ROOT CAUSE (the issue)** — the timers of the RP2350 had no model: `git ls-files crates/semulith-board/src/rp2350_timer.rs` named no file.
- [x] **FIX** — `profiles/rp2350-timer-lab-v0/`, `docs/models/rp2350-timer-lab-v0/`, `crates/semulith-board/src/rp2350_timer.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`; the timer of the RP2040 (`rp2040_timer.rs`), which is inside this one, takes many ticks at once now.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 1315 passed; 0 failed`, with the 19 expected steps and 74 checks; `python3 -B target/hazard3/devices/mutate.py timer rp2350_timer` → 97 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 1315 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2350.2` slice j (`2026-12-31`, `SEMULITH-PT-0012`):

- [x] **ROOT CAUSE (the issue)** — the watchdog of the RP2350 had no model: `git ls-files crates/semulith-board/src/rp2350_watchdog.rs` named no file.
- [x] **FIX** — `profiles/rp2350-watchdog-lab-v0/`, `docs/models/rp2350-watchdog-lab-v0/`, `crates/semulith-board/src/rp2350_watchdog.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 1323 passed; 0 failed`, with the 9 expected steps and 54 checks; `python3 -B target/hazard3/devices/mutate.py watchdog rp2350_watchdog` → 48 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 1323 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2350.2` slice k (`2026-12-31`, `SEMULITH-PT-0013`):

- [x] **ROOT CAUSE (the issue)** — the boot RAM of the RP2350 had no model: `git ls-files crates/semulith-board/src/rp2350_bootram.rs` named no file.
- [x] **FIX** — `profiles/rp2350-bootram-lab-v0/`, `docs/models/rp2350-bootram-lab-v0/`, `crates/semulith-board/src/rp2350_bootram.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`; the bus of the chip (`rp2040_bus.rs`), on which a memory can now take a narrow write by itself.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 1342 passed; 0 failed`, with the 11 expected steps and 40 checks; `python3 -B target/hazard3/devices/mutate.py bootram rp2350_bootram` → 30 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 1342 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2350.2` slice l (`2026-12-31`, `SEMULITH-PT-0014`):

- [x] **ROOT CAUSE (the issue)** — the power-on machine of the RP2350 had no model: `git ls-files crates/semulith-board/src/rp2350_psm.rs` named no file.
- [x] **FIX** — `profiles/rp2350-psm-lab-v0/`, `docs/models/rp2350-psm-lab-v0/`, `crates/semulith-board/src/rp2350_psm.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 1349 passed; 0 failed`, with the 19 expected steps and 52 checks; `python3 -B target/hazard3/devices/mutate.py psm rp2350_psm` → 61 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 1349 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2350.2` slice m (`2026-12-31`, `SEMULITH-PT-0015`):

- [x] **ROOT CAUSE (the issue)** — the ring oscillator of the RP2350 had no model: `git ls-files crates/semulith-board/src/rp2350_rosc.rs` named no file.
- [x] **FIX** — `profiles/rp2350-rosc-lab-v0/`, `docs/models/rp2350-rosc-lab-v0/`, `crates/semulith-board/src/rp2350_rosc.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 1358 passed; 0 failed`, with the 16 expected steps and 96 checks; `python3 -B target/hazard3/devices/mutate.py rosc rp2350_rosc` → 114 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 1358 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2350.2` slice n (`2026-12-31`, `SEMULITH-PT-0016`):

- [x] **ROOT CAUSE (the issue)** — the flash interface of the RP2350 had no model: `git ls-files crates/semulith-board/src/rp2350_qmi.rs` named no file.
- [x] **FIX** — `profiles/rp2350-qmi-lab-v0/`, `docs/models/rp2350-qmi-lab-v0/`, `crates/semulith-board/src/rp2350_qmi.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 1355 passed; 0 failed`, with the 18 expected steps and 112 checks; `python3 -B target/hazard3/devices/mutate.py qmi rp2350_qmi` → 143 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 1355 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2350.2` slice o (`2026-12-31`, `SEMULITH-PT-0017`):

- [x] **ROOT CAUSE (the issue)** — the cache of the external memories of the RP2350 had no model: `git ls-files crates/semulith-board/src/rp2350_xip.rs` named no file.
- [x] **FIX** — `profiles/rp2350-xip-lab-v0/`, `docs/models/rp2350-xip-lab-v0/`, `crates/semulith-board/src/rp2350_xip.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 1368 passed; 0 failed`, with the 20 expected steps and 136 checks; `python3 -B target/hazard3/devices/mutate.py xip rp2350_xip` → 122 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 1368 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2350.2` slice p (`2026-12-31`, `SEMULITH-PT-0018`):

- [x] **ROOT CAUSE (the issue)** — the identity and the settings of the RP2350 had no model: `git ls-files crates/semulith-board/src/rp2350_sys.rs` named no file.
- [x] **FIX** — `profiles/rp2350-sys-lab-v0/`, `docs/models/rp2350-sys-lab-v0/`, `crates/semulith-board/src/rp2350_sys.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 1376 passed; 0 failed`, with the 7 expected steps and 54 checks; `python3 -B target/hazard3/devices/mutate.py sys rp2350_sys` → 51 planted faults, all caught.
- [x] **NO REGRESSION** — the board crate's other tests are among these 1376 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-RP2350.3` slice a (`2026-12-31`, `SEMULITH-PT-0019`):

- [x] **ROOT CAUSE (the issue)** — no program for a RISC-V processor could be written within a crate, and the chip needs one of its own at its start: `git ls-files crates/semulith-core/src/asm.rs` named no file.
- [x] **FIX** — `crates/semulith-core/src/asm.rs` with `asm/tests.rs` and `examples/riscv_text.rs`; `crates/semulith-verify/tests/riscv_text.rs`; `scripts/compare_riscv_text.py`, and in `scripts/compare_text.py` a text that stands for several instructions. The core crate now needs `semulith-asm`, so `scripts/probe_c_engine.py` and `scripts/probe_c_guest_image.py`, which copy the crate alone, take over all that it needs.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-core` → `test result: ok. 292 passed; 0 failed`; `cargo test -p semulith-verify --test riscv_text` → `test result: ok. 2 passed; 0 failed`; `RISCV-TEXT --self-test: 8 pass / 0 fail`; 40,800 instructions the same as LLVM's.
- [x] **NO REGRESSION** — `python3 scripts/compare_avr_text.py`, `compare_thumb_text.py` and `compare_thumb2_text.py` → 67,034, 112,593 and 175,735 instructions the same as LLVM's, `0 different` in each. No rule of the engine changed, and its tests are among those above: `cargo test -p semulith-core` → `test result: ok. 292 passed; 0 failed`.
- [x] **LOCKSTEP** — the tree and its row, the crate table, the tool table, the processor's book, the reference of the crates, live documents.

`MCU-RP2350.1` slice c (`2026-12-31`, `SEMULITH-PT-0020`):

- [x] **ROOT CAUSE (the issue)** — one step was one cycle for this processor, although its data sheet has a table: `git ls-files crates/semulith-core/src/pace_hazard3.rs` named no file.
- [x] **FIX** — `crates/semulith-core/src/pace_hazard3.rs` with its tests. A board asks it after each instruction and adds what its bus makes the processor wait.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-core --lib` → `test result: ok. 311 passed; 0 failed`; the 52 cycles of the data sheet's example among them; 159 changes to single lines, 31 refused by the compiler, 7 that change nothing, and 121 of the other 121 noticed.
- [x] **NO REGRESSION** — nothing uses the times yet, and no rule of the engine changed: `cargo test -p semulith-core --lib` → `311 passed; 0 failed`.
- [x] **LOCKSTEP** — the tree, the processor's book, the live documents.

`MCU-RP2350.3` slice b (`2026-12-31`, `SEMULITH-PT-0021`):

- [x] **ROOT CAUSE (the issue)** — a processor and seventeen kinds of devices had models, and nothing put them together: `git ls-files crates/semulith-board/src/rp2350.rs` named no file.
- [x] **FIX** — `crates/semulith-board/src/rp2350.rs` with `bus.rs`, `pins.rs` and its tests; `Pads::driven` in `rp2350_pads.rs` says what a pad drives, and `passes` in `timekeeping.rs` of the core gives `mcycle` the cycles of a step beyond its first.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board --lib` → `test result: ok. 1440 passed; 0 failed`; every line of the three files changed in turn: 639 changes, 34 refused by the compiler, 16 that change nothing, and 589 of the other 589 noticed by a test.
- [x] **NO REGRESSION** — the tests of the boards and of the other chips are among these: `cargo test -p semulith-board --lib` → `1440 passed; 0 failed`. No device that another chip has was changed.
- [x] **LOCKSTEP** — a decision record on what the data sheet leaves open, the plan's chapter, the live documents. The chip has no dossier yet: that is slice d.

`MCU-RP2350.3` slice c (`2026-12-31`, `SEMULITH-PT-0022`):

- [x] **ROOT CAUSE (the issue)** — the chip began at an address in its ROM and the project had nothing to put there: `git ls-files crates/semulith-board/src/rp2350/rom.s` named no file.
- [x] **FIX** — `crates/semulith-board/src/rp2350/rom.s` with `rom.rs` and its tests in `tests/rom.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board --lib` → `test result: ok. 1464 passed; 0 failed`; each instruction left out, each number changed and each branch turned once: 540 changes, 0 refused by the assembler, 16 that change nothing, and 524 of the other 524 noticed by a test.
- [x] **NO REGRESSION** — the tests of the chip are among these, with their own ROMs: `cargo test -p semulith-board --lib` → `1464 passed; 0 failed`.
- [x] **LOCKSTEP** — the plan's chapter, the live documents.

`MCU-RP2350.4` slice a (`2026-12-31`, `SEMULITH-PT-0023`):

- [x] **ROOT CAUSE (the issue)** — a fifth board would have been a fifth copy of the same run: `git grep -c "still running after" -- crates/semulith-cli/src/board` counted one in each of the four files.
- [x] **FIX** — `crates/semulith-cli/src/board/micro.rs`, and `hifive1.rs`, `pico.rs`, `uno.rs` and `microbit.rs` on it.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-cli --test board` → `test result: ok. 134 passed; 0 failed`, with the tests as they were; 18 faults planted in the shared part, all caught.
- [x] **NO REGRESSION** — `cargo test -p semulith-cli --bin semulith` → `test result: ok. 32 passed; 0 failed`. No test of another board or command was changed.
- [x] **LOCKSTEP** — nothing changes for a person who uses the command, so the book stays as it is; the live documents name the step.

`MCU-RP2350.4` slice b (`2026-12-31`, `SEMULITH-PT-0024`):

- [x] **ROOT CAUSE (the issue)** — no board had an RP2350: `git ls-files crates/semulith-board/src/pico2.rs` named no file, and the command refused the name, `rc=2`.
- [x] **FIX** — `crates/semulith-board/src/pico2.rs`, `pico/outside.rs` for both Picos, `crates/semulith-cli/src/board/pico2.rs`, and the example `examples/pico2/`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-cli --test board` → `test result: ok. 145 passed; 0 failed`; `cargo test -p semulith-board --lib` → `test result: ok. 1472 passed; 0 failed`; 65 changes to the lines of the board, 7 refused by the compiler, 4 that change nothing, and 54 of the other 54 noticed; 23 faults planted in the command, all caught.
- [x] **NO REGRESSION** — the tests of the first Pico, whose surroundings moved to their own file, and of the other boards are among these: `test result: ok. 145 passed; 0 failed`.
- [x] **LOCKSTEP** — the book's pages "First steps", "Boards with a microcontroller" and "Commands" with the example, `README.md`, the plan's chapter, the toolbox, the live documents. The board has no dossier yet: that is slice c, and the tree says so.

## Changelog

- `2026-12-31`: `.4` slice b (`SEMULITH-PT-0024`): the Raspberry Pi Pico 2 runs programs from the command.
- `2026-12-31`: `.4` slice a (`SEMULITH-PT-0023`): one run for all boards with a microcontroller.
- `2026-12-31`: `.3` slice c (`SEMULITH-PT-0022`): the boot program of the RP2350.
- `2026-12-31`: `.3` slice b (`SEMULITH-PT-0021`): the RP2350 as a machine.
- `2026-12-31`: `.1` slice c (`SEMULITH-PT-0020`): the times of the Hazard3.
- `2026-12-31`: `.3` slice a (`SEMULITH-PT-0019`): RISC-V programs as text.
- `2026-12-31`: `.2` slice p done (`SEMULITH-PT-0018`): the identity and the settings.
- `2026-12-31`: `.2` slice o done (`SEMULITH-PT-0017`): the cache of the external memories.
- `2026-12-31`: `.2` slice n done (`SEMULITH-PT-0016`): the flash interface.
- `2026-12-31`: `.2` slice m done (`SEMULITH-PT-0015`): the ring oscillator.
- `2026-12-31`: `.2` slice l done (`SEMULITH-PT-0014`): the power-on machine.
- `2026-12-31`: `.2` slice k done (`SEMULITH-PT-0013`): the boot RAM.
- `2026-12-31`: `.2` slice j done (`SEMULITH-PT-0012`): the watchdog.
- `2026-12-31`: `.2` slice i done (`SEMULITH-PT-0011`): the timers.
- `2026-12-31`: `.2` slice h done (`SEMULITH-PT-0010`): the processors' own block.
- `2026-12-31`: `.2` slice g done (`SEMULITH-PT-0009`): the pin functions.
- `2026-12-31`: `.2` slice f done (`SEMULITH-PT-0008`): the pads.
- `2026-12-31`: `.2` slice e done (`SEMULITH-PT-0007`): the clock generators.
- `2026-12-31`: `.2` slice d done (`SEMULITH-PT-0006`): the PLL.
- `2026-12-31`: `.2` slice c done (`SEMULITH-PT-0005`): the crystal oscillator.
- `2026-12-31`: `.2` slice b done (`SEMULITH-PT-0004`): the tick generators.
- `2026-12-31`: `.2` slice a done (`SEMULITH-PT-0003`): the reset controller.
- `2026-12-31`: `.1` slice b (`SEMULITH-PT-0002`): the core's own interrupt controller.
- `2026-12-31`: `.1` slice a (`SEMULITH-PT-0001`): the Hazard3 as a registered unit.
- `2026-12-31`: opened, from the user's word of `2026-12-25`.
