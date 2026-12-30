# Introduction

`rp2040-pll-lab-v0` is a **PLL** of the RP2040, the microcontroller of the Raspberry Pi Pico. A PLL makes a fast clock from a slow one: it multiplies the 12 MHz of the
Pico's crystal by 125, for example, and divides the result by 12, which gives 125 MHz. The chip has two, one for the system and one for USB.

The dossier, `profiles/rp2040-pll-lab-v0/`, is the block's **contract**: four registers and 23 rules, 10 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2040_pll.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2040.3`).
