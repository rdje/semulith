# Introduction

`avre-plus-lab-v0` is a model of Microchip's **AVR** processor of 8 bits, as it stands in the ATmega328P. That is the chip of the Arduino UNO, on which many
people have written their first program for a microcontroller.

It is unlike the other processors of this project in three ways:

- **Its registers have 8 bits**, and there are 32 of them. A larger number lies in several registers, and an addition of 32 bits takes four instructions.
- **It has two memories.** The program is in one, counted in words of 16 bits, and the data in another one, counted in bytes. A load cannot read the
  program; a special instruction does.
- **Its registers are also data.** A program can reach a register, the stack pointer or the flags through an address, like a byte of its memory.

Its instructions are data and not code, as with the other processors here, and each small program that checks it has a record of what it should do, written
before it ran.

The unit is the processor alone. The chip around it has fifteen devices, each a unit of its own (`atmega328p-…-lab-v0`), and the board is
`uno-r3-lab-v0`.

`DOSSIER.md` beside the definition has the processor on one page.

> **Status: experimental.** The engine does what 373 hand-made records say, and what QEMU does on random programs. No gate has judged the unit, no
> decision releases it, and nothing has been compared with a real chip.
