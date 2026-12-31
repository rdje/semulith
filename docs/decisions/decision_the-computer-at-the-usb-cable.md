# The computer at the USB cable is the project's own, and it knows serial ports only

- **Type:** `decision`
- **Date:** `2026-12-31`
- **Status:** `active`
- **Owner / source:** `MCU-RP2040.4` slice c: the first board whose programs print over USB.
answers: Who is at the other end of a board's USB cable, and what does the user see of it?

## The question

A program for the Raspberry Pi Pico can print over USB. Somebody has to be at the other end of the cable, or a person sees nothing of it: a device says nothing
until a computer has reset it, given it an address, read its descriptions and opened its port.

## The decision

1. **It is a small computer of the project's own** (`crates/semulith-board/src/usb_host.rs`), packet by packet and with the times of the standard. It lets a new
   device settle for 100 ms, resets the bus for 50 ms, sends a frame each millisecond, and opens the first serial port of the communications class that it finds.
2. **It is there only if the user asks for it**, with `--console=usb`. What comes from the port is what the user sees, and what the user types goes to it.
3. **It judges the device.** It gives one up that is silent three times in a row, that puts a request off for five seconds, that refuses what every device has to
   do, or whose descriptions do not fit together. The command says which of these it was.
4. **It knows no disks, no keyboards and no hubs.** Each of them would be a part of its own.

## Why

- A mistake in the USB part of a program shows here as at a real computer: the port does not open.
- Nothing of it depends on the machine that Semulith runs on, so each run is the same.

## Rejected

- **The real USB of the user's machine.** Runs would differ from each other, and many systems ask for rights that a simulator should not have.
- **Taking the characters out of the controller's memory.** A program would be seen without having done anything right.
- **A computer that is always there.** A chip whose processors sleep has to look at the bus all the time then, which makes each program slower. The command says
  instead when a program shows itself at a cable where nobody is.

## What follows

- Before a program is seen over USB, about 160 ms of the board's time pass, as at a real computer.
