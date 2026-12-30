# Introduction

`nrf52833-power-lab-v0` is the **power control** (POWER) of the nRF52833, the chip of the micro:bit V2. It warns a program before the battery is empty, turns sections of
the memory off, puts the chip into its deepest sleep, and says after a reset why it came. Two bytes outlive a reset, so that a program can leave a message for the
next start: this is how a micro:bit gets into the mode for pairing or for a new program.

The dossier, `profiles/nrf52833-power-lab-v0/`, is the block's **contract**: 46 registers and 54 rules, 19 of which record something the product specification
leaves open. The model is `crates/semulith-board/src/nrf52833_power.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-NRF52833.3`).
