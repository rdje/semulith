# Introduction

`rp2350-rosc-lab-v0` is the **ring oscillator** of the RP2350, the microcontroller of the Raspberry Pi Pico 2. It is a ring of up to eight stages on the chip
itself, needs no crystal, and is the first clock after a power-up. A program can make it faster, use it as a source of random bits, or switch it off
once the crystal runs.

The dossier, `profiles/rp2350-rosc-lab-v0/`, is the block's **contract**: ten registers and 48 rules, 23 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2350_rosc.rs`. This book says what the unit is built from and how far to trust it.

## How a program uses it

It gives the chip its nominal clock, without the random drives, and draws a random byte:

```c
#define ROSC 0x400E8000
#define REG(at) (*(volatile unsigned *)(ROSC + (at)))
REG(0x04) = 0x96960000;            /* FREQA: no extra drive, none at random */
REG(0x14) = 0xAA00 + 8;            /* DIV: password and divider */
unsigned byte = 0;
for (int i = 0; i < 8; i++) byte = byte << 1 | (REG(0x20) & 1);
```

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2350.3`).
