# Introduction

`nrf52833-wdt-lab-v0` is the **watchdog** (WDT) of the nRF52833, the chip of the micro:bit V2. A counter goes down with the slow clock, and at its end it resets the chip.
A program that works has to ask for a reload in time. Up to eight parts of it can be watched at once: the counter begins again only when each of them has asked.

The dossier, `profiles/nrf52833-wdt-lab-v0/`, is the block's **contract**: 17 registers and 39 rules, 14 of which record something the product specification
leaves open. The model is `crates/semulith-board/src/nrf52833_wdt.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-NRF52833.3`).
