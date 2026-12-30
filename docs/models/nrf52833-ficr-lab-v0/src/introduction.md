# Introduction

`nrf52833-ficr-lab-v0` is the **factory registers** (FICR) of the nRF52833, the chip of the micro:bit V2. The maker writes into each chip what it is and what makes it
different from all others. Programs use it: the micro:bit makes its own name out of the identifier, and the start-up code asks for the version before it works around
a fault of the chip.

The dossier, `profiles/nrf52833-ficr-lab-v0/`, is the block's **contract**: 44 registers and 21 rules, 6 of which record something the product specification
leaves open. The model is `crates/semulith-board/src/nrf52833_ficr.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-NRF52833.3`).
