# Introduction

`rp2040-resets-lab-v0` is the **reset controller** of the RP2040, the microcontroller of the Raspberry Pi Pico. After a power-up most of the chip stands
still: the pins, the timer, the serial ports and 22 other parts are held in reset, and a program lets go what it needs.

The dossier, `profiles/rp2040-resets-lab-v0/`, is the block's **contract**: three registers and 17 rules, 7 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2040_resets.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2040.3`).
