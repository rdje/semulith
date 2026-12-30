# Introduction

`rp2040-xosc-lab-v0` is the **crystal oscillator** of the RP2040, the microcontroller of the Raspberry Pi Pico. It drives a crystal beside the chip, waits until the
crystal swings well, and then gives a clock that is more exact than anything on the chip itself. The PLLs multiply this clock.

The dossier, `profiles/rp2040-xosc-lab-v0/`, is the block's **contract**: five registers and 33 rules, 14 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2040_xosc.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2040.3`).
