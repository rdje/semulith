# Introduction

`rp2040-ssi-lab-v0` is the **interface of the flash memory** of the RP2040, the microcontroller of the Raspberry Pi Pico. The chip has no flash memory of its own. Its
programs are in a small part beside it, and come in over four data lines.

The dossier, `profiles/rp2040-ssi-lab-v0/`, is the block's **contract**: 28 registers and 82 rules, 33 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2040_ssi.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2040.3`).
