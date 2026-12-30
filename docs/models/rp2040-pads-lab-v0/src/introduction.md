# Introduction

`rp2040-pads-lab-v0` is the **pads** of the RP2040, the microcontroller of the Raspberry Pi Pico. A pad stands between a pin's function and the wire outside. It can
drive the wire, listen to it, pull it up or down, or keep the last level.

The dossier, `profiles/rp2040-pads-lab-v0/`, is the block's **contract**: 40 registers and 23 rules, 7 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2040_pads.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2040.3`).
