# Introduction

`rp2040-vreg-lab-v0` is the **supply and the reset** of the RP2040, the microcontroller of the Raspberry Pi Pico: a voltage regulator for the core of the
chip, and what holds the chip in reset until its voltage is good.

The dossier, `profiles/rp2040-vreg-lab-v0/`, is the block's **contract**: three registers and 40 rules, 10 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2040_vreg.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2040.3`).
