# Introduction

`rp2040-io-lab-v0` is the **functions of the pins** of the RP2040, the microcontroller of the Raspberry Pi Pico. A device of the chip has no pin of its own. A
program chooses for each of 30 pins which device has it, and there are six more for the flash memory. On the way a signal can be inverted or
forced, and each pin can interrupt a processor.

The dossier, `profiles/rp2040-io-lab-v0/`, is the block's **contract**: 122 registers and 30 rules, 9 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2040_io.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2040.3`).
