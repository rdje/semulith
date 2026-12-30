# Introduction

`rp2040-psm-lab-v0` is the **power-on state machine** of the RP2040, the microcontroller of the Raspberry Pi Pico. It lets 17 parts of the chip come
out of reset one after another, from the first oscillator to the processors.

The dossier, `profiles/rp2040-psm-lab-v0/`, is the block's **contract**: four registers and 28 rules, 11 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2040_psm.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2040.3`).
