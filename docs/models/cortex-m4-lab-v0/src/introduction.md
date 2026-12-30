# Introduction

`cortex-m4-lab-v0` is a model of Arm's **Cortex-M4** with its floating-point unit. It is the processor of a great many microcontrollers: 32 bits, no cache, instructions
of 16 and 32 bits, products and saturating sums for signals, and numbers of single precision. An interrupt calls an ordinary function: the processor itself
puts the registers on the stack and takes them back.

The model is the processor as it stands in Nordic's nRF52833, the chip of the second micro:bit: with 48 interrupts of eight priorities, eight protected
regions and a timer. This unit is the processor alone; the chip around it is work of its own (`MCU-NRF52833`).

## Using it

A program can be written as text and run in a few lines. The main book's chapter on Arm's processors, `docs/book/src/plan/arm.md`, shows it, and
the 27 guests in `profiles/cortex-m4-lab-v0/guests/` are programs to read: each has a record beside it that says what every step changes, and why.

`DOSSIER.md` beside the definition has the processor on one page.

> **Status: experimental.** The engine does what 1272 hand-made records say, and what QEMU does on random programs. No gate has judged the unit, no
> decision releases it, and nothing has been compared with a real chip.
