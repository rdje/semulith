# Introduction

`nrf52833-ppi-lab-v0` is the **programmable interconnect** (PPI) of the nRF52833, the chip of the micro:bit V2. Each of its 32 channels waits for one event
and then starts one or two tasks. A program chooses the event and the tasks by the addresses of their registers. After that the processor is not
needed: a timer can start a measurement, and the end of the measurement can stop the timer.

The dossier, `profiles/nrf52833-ppi-lab-v0/`, is the block's **contract**: 93 registers and 21 rules, 6 of which record something the product specification
leaves open. The model is `crates/semulith-board/src/nrf52833_ppi.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-NRF52833.3`).
