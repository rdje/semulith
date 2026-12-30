# Introduction

`nrf52833-gpiote-lab-v0` is the device for the **tasks and events of pins** (GPIOTE) of the nRF52833, the chip of the micro:bit V2. It has eight channels, and each can
have one pin. An edge at the pin becomes an event, which can interrupt the program. Or a task changes the pin, so that a timer can blink a light
without the processor.

The dossier, `profiles/nrf52833-gpiote-lab-v0/`, is the block's **contract**: 43 registers and 34 rules, 15 of which record something the product specification
leaves open. The model is `crates/semulith-board/src/nrf52833_gpiote.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-NRF52833.3`).
