# Introduction

`nrf52833-rtc-lab-v0` is a **real-time counter** (RTC) of the nRF52833, the chip of the micro:bit V2. It counts the steps of a slow clock of 32,768 Hz, which goes
on while the processor and the fast clocks rest. A program writes a value to wait for, sleeps, and is woken when the counter arrives.

The dossier, `profiles/nrf52833-rtc-lab-v0/`, is the block's **contract**: 21 registers and 38 rules, 12 of which record something the product specification
leaves open. The model is `crates/semulith-board/src/nrf52833_rtc.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-NRF52833.3`).
