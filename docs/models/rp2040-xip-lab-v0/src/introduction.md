# Introduction

`rp2040-xip-lab-v0` is the **cache of the flash memory** of the RP2040, the microcontroller of the Raspberry Pi Pico. A program runs from a memory
beside the chip, over a few wires. The cache keeps the 16 KiB that were read last, so that most instructions come at once.

The dossier, `profiles/rp2040-xip-lab-v0/`, is the block's **contract**: eight registers and 68 rules, 24 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2040_xip.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2040.3`).
