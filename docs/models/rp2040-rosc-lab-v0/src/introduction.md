# Introduction

`rp2040-rosc-lab-v0` is the **ring oscillator** of the RP2040, the microcontroller of the Raspberry Pi Pico. It is a ring of up to eight stages on the chip
itself, needs no crystal, and is the first clock after a power-up. A program can make it faster, use it as a source of random bits, or switch it off
once the crystal runs.

The dossier, `profiles/rp2040-rosc-lab-v0/`, is the block's **contract**: nine registers and 43 rules, 19 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2040_rosc.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2040.3`).
