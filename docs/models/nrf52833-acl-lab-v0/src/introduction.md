# Introduction

`nrf52833-acl-lab-v0` is the **access control lists** (ACL) of the nRF52833, the chip of the micro:bit V2. A loader that starts first can protect itself with them: it names a region
of the flash, and what is forbidden there. No later program can take that back, because each register can be written once. Only a reset clears them, and then the loader
is the first one again.

The dossier, `profiles/nrf52833-acl-lab-v0/`, is the block's **contract**: 24 registers and 29 rules, 11 of which record something the product specification
leaves open. The model is `crates/semulith-board/src/nrf52833_acl.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-NRF52833.3`).
