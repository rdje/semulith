# Introduction

`rp2350-sys-lab-v0` is the **identity and the settings** of the RP2350, the microcontroller of the Raspberry Pi Pico 2. A program asks here on which chip it
runs, and sets what belongs to no other block.

The dossier, `profiles/rp2350-sys-lab-v0/`, is the block's **contract**: eleven registers and 27 rules, 10 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2350_sys.rs`. This book says what the unit is built from and how far to trust it.

## How a program uses it

## How a program uses it

It asks how many pins it has, before it uses one of the upper ones:

```c
int has_80_pins = (*(volatile unsigned *)0x40000004 & 1) == 0;
```

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2350.3`).
