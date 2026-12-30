# Introduction

`nrf52833-nvmc-lab-v0` is the **flash** of the nRF52833 with its controller (NVMC). A program stands in it, and stays there without a battery. A store can only make zeros out of ones.
To write something new, a program first erases a whole page of 4 KiB, which takes almost a tenth of a second. A processor that fetches its instructions from the flash
stands still in the meantime.

The dossier, `profiles/nrf52833-nvmc-lab-v0/`, is the block's **contract**: 12 registers and 49 rules, 24 of which record something the product specification
leaves open. The model is `crates/semulith-board/src/nrf52833_nvmc.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-NRF52833.3`).
