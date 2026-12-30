# The RP2040's boot program is the project's own, and an owner can put in the real one

- **Type:** `decision`
- **Date:** `2026-12-30`
- **Status:** `active`
- **Owner / source:** `MCU-RP2040.3` slice b (`SEMULITH-RP-0022`), which answers the tree's open question. The call is the engineer's under [`decision_findings-are-the-engineers-to-call.md`](decision_findings-are-the-engineers-to-call.md).
answers: Which boot program does the model of the RP2040 run, may the real one be used, and what does a program miss with the one that is here?

## The question

The first instruction of an RP2040 comes from a ROM of 16 KiB in the chip. The program there reads the start of the flash memory, checks it and starts
it, and other programs call functions in it. Raspberry Pi publishes its source. May the project use it?

## What its licence says

The repository `raspberrypi/pico-bootrom-rp2040` has a licence of the BSD kind for everything "EXCLUDING the contents of the files bootrom/mufplib.S and
bootrom/mufplib-double.S, which are licensed separately". These two hold the arithmetic of numbers with a fraction. Their own first lines grant "a non-exclusive
license to use the software solely on a Raspberry Pi RP2040 device. No other use is permitted under the terms of this license", and add that the software "is also
available from the copyright owner under GPLv2 licence". Both were read on `2026-12-30`.

A model is not an RP2040 device. So the whole ROM may not be run here under its own terms, and this project gives nobody a copy.

## What the model has instead

`crates/semulith-board/src/rp2040/rom.s` is a boot program of the project, written from the data sheet (§2.8) and not from the published source. It does what a
program can see of the start:

- The second processor sleeps until the first one launches it over the mailboxes (§2.8.2).
- A program named in the watchdog's scratch registers is started (§2.8.1.1).
- Else the button is asked, and the second stage is read from the flash memory with each form of the clock in turn, checked, and started.
- The table of functions has those for bits and for memory, those for the flash memory, and the ones that do not return (§2.8.3).

It does not have USB: where the real program becomes a USB drive, this one stops. It has no arithmetic for numbers with a fraction, and no program finds a function for
it in the table. A program of the maker's kit that calculates with fractions looks them up there, and needs the real ROM.

**The owner of an RP2040 can use the ROM of that chip**: `Made::rom` takes any 16 KiB. The project does not fetch it, hold it, or ask for it.

## What was not chosen

- The published source without the two files: it would still be a second boot program under a licence of its own, for a start that the data sheet describes well enough.
- The two files under the GPL: the choice of a licence for everything that is linked with it, for a few functions.
- No boot program, and a start at the second stage: the launch of the second processor and the functions would be missing, and the start would not be the chip's.

## What would change it

A program that is wanted here and needs arithmetic from the ROM. Then those functions are written from the data sheet's list (§2.8.3.2.2), and compared with the
computer's own arithmetic bit for bit.
