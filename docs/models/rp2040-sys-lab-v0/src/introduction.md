# Introduction

`rp2040-sys-lab-v0` is the **identity and the settings** of the RP2040, the microcontroller of the Raspberry Pi Pico. A program asks here on which chip it
runs, and sets what belongs to no other block.

The dossier, `profiles/rp2040-sys-lab-v0/`, is the block's **contract**: eleven registers and 25 rules, 10 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2040_sys.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2040.3`).
