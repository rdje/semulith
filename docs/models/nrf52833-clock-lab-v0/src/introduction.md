# Introduction

`nrf52833-clock-lab-v0` is the **clock control** (CLOCK) of the nRF52833, the chip of the micro:bit V2. The processor always has a fast clock. For the radio and for USB a program
has to start a crystal that keeps time better. The slow clock of 32,768 Hz stands at first. It counts time while the processor sleeps, and it can come from an
oscillator inside the chip, from a crystal, or from the fast clock.

The dossier, `profiles/nrf52833-clock-lab-v0/`, is the block's **contract**: 25 registers and 61 rules, 30 of which record something the product specification
leaves open. The model is `crates/semulith-board/src/nrf52833_clock.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-NRF52833.3`).
