# Introduction

`nrf52833-twim-lab-v0` is a **two-wire master** (TWIM) of the nRF52833. A program names a device by its address, and a buffer in the memory. The master sends the address on the
two wires of an I2C bus, and then the bytes of the buffer, or it fills the buffer with what the other device sends. It says when the last byte begins, when the transfer has
ended, and when nobody has answered. Sensors are read this way.

The dossier, `profiles/nrf52833-twim-lab-v0/`, is the block's **contract**: 30 registers and 76 rules, 47 of which record something the product specification
leaves open. The model is `crates/semulith-board/src/nrf52833_twim.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-NRF52833.3`).
