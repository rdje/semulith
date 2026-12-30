# Introduction

`nrf52833-uarte-lab-v0` is a **serial port** (UARTE) of the nRF52833. A program names a buffer in the memory and starts the port. The port then fetches one byte after the
other and sends it bit by bit, while the processor does something else. In the other direction it stores what arrives. The micro:bit talks to a computer this way.

The dossier, `profiles/nrf52833-uarte-lab-v0/`, is the block's **contract**: 34 registers and 72 rules, 35 of which record something the product specification
leaves open. The model is `crates/semulith-board/src/nrf52833_uarte.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-NRF52833.3`).
