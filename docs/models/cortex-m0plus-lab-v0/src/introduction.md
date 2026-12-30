# Introduction

`cortex-m0plus-lab-v0` is a model of Arm's **Cortex-M0+**, the smallest of Arm's processors for microcontrollers. It has 32 bits, no cache and no
floating point, and runs the short Thumb instructions of the architecture Armv6-M. An interrupt calls an ordinary function: the processor itself
puts the registers on the stack and takes them back.

The model is the processor as it stands in Raspberry Pi's RP2040, the chip of the Pico: with 26 interrupts, eight protected regions, a timer, and a
multiplication in one cycle. The chip has two of them. This unit is one processor alone; the chip around it is work of its own (`MCU-RP2040`).

It is the project's first processor that is not RISC-V and not a DSP, and it has an engine of its own. Two things are the same as before: the instructions
are data and not code, and a program that nobody has run yet has a record of what it should do.

`DOSSIER.md` beside the definition has the processor on one page.

> **Status: experimental.** The engine does what 494 hand-made records say, and what QEMU does on random programs. No gate has judged the unit, no
> decision releases it, and nothing has been compared with a real chip.
