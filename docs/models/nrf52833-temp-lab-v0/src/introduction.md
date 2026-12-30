# Introduction

`nrf52833-temp-lab-v0` is the **temperature sensor** (TEMP) of the nRF52833, the chip of the micro:bit V2. It measures how warm the chip itself is, not the air around
it. A program starts one measurement, waits for its event and reads the result in quarters of a degree Celsius.

The dossier, `profiles/nrf52833-temp-lab-v0/`, is the block's **contract**: 23 registers and 29 rules, 14 of which record something the product specification
leaves open. The model is `crates/semulith-board/src/nrf52833_temp.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-NRF52833.3`).
