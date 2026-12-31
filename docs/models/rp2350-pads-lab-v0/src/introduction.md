# Introduction

`rp2350-pads-lab-v0` is the **pads** of the RP2350, the microcontroller of the Raspberry Pi Pico 2. A pad stands between a pin's function and the wire outside. It can
drive the wire, listen to it, pull it up or down, or keep the last level. A latch in front of it can hold all that while the rest of the chip sleeps.

The dossier, `profiles/rp2350-pads-lab-v0/`, is the block's **contract**: 58 registers and 30 rules, 8 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2350_pads.rs`. This book says what the unit is built from and how far to trust it.

## How a program uses it

It prepares a pin for a button to ground. The latch of the pad is shut after a power-up, and the input is off, so without this line the program reads 0
for ever:

```c
#define PADS 0x40038000
#define PAD(pin) (*(volatile unsigned *)(PADS + 4 + 4 * (pin)))
PAD(14) = 0x5A;                           /* IE, 4 mA, PUE, SCHMITT, and ISO is clear */
```

A program for the RP2040 often leaves the pads alone, because each input is on there. On this chip it has to write them.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2350.3`).
