# The laboratory's Arduino UNO: its fuses, its boot loader, and its terminal

- **Type:** `decision`
- **Date:** `2026-12-30`
- **Status:** `active`
- **Owner / source:** `MCU-AVR.4` slice a (`SEMULITH-AV-0019`): the board `uno-r3-lab-v0`.
answers: How is the chip of the laboratory's Arduino UNO set up, what stands in place of its boot loader and of its USB chip, and when has a program ended?

## The question

The board's circuit diagram says what is around the chip. It does not say how the chip was set up when the board was made, and two parts of it have no document
that the project holds: the boot loader that the maker writes into the chip, and the second chip, an ATmega16U2, that makes a USB port of the serial line.

## The decision

1. **The fuses are `FF`, `DE` and `FD`, and the lock bits `CF`.** This is a crystal with the longest start, a reset when the supply falls below 2.7 V, and a boot loader of 512 bytes at which
   the chip begins and which no program can overwrite. They are a choice of the laboratory: the maker's own list is not among the documents held here. The model takes fuses from no file, and says so if a file has some.
2. **A jump stands in place of the boot loader.** One instruction, `jmp 0`, at the byte address `7E00`. A program begins as on the real board after the boot loader has waited in vain,
   only without that wait. Nobody can send a new program over the serial line. A file that brings something for this section replaces the jump, and the chip begins there.
3. **A terminal stands in place of the ATmega16U2.** It reads the levels of the line, in the middle of each bit, at 9,600 bits a second or at what `--serial-rate` says. On the real board the
   rate of the USB side is the one that the person sets as well, so a wrong one gives rubbish on both. A real terminal that opens the port also resets the chip; the button of the model can do that, and the command does not.
4. **The resonator has exactly 16 MHz.** A real resonator is less exact than a crystal, so a program that counts the time of a day goes wrong sooner on the real board.
5. **A program has ended** when nothing but the button can move the chip: its interrupts are off, it jumps to where it is or sleeps, the watchdog stands, and no character is on its way. C programs end so after `main`. Most
   programs for this board have no end, and use up their steps.
6. **The EEPROM is erased** unless the file has something for it, and nothing keeps it after the run.

## Rejected

- **The maker's boot loader as a file in this repository.** It can be built and brought by whoever has it, and most programs do not notice the difference.
- **A model of the ATmega16U2.** No data sheet of it is held here. What a program can see of it is one line in each direction.
- **Fuses from the file.** A real programmer writes them only when it is told to, and the boot loader of the board cannot.

## What follows

Options for the button, for voltages at the pins A0 to A5, and for a file that keeps the EEPROM are later slices of the leaf.
