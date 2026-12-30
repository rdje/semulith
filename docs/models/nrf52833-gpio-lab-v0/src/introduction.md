# Introduction

`nrf52833-gpio-lab-v0` is a **port of pins** (GPIO) of the nRF52833, the chip of the micro:bit V2. A program makes a pin an output or an input, and chooses how it
drives and pulls its wire. A pin can also wait for a level, and wake the chip with it. The two buttons of the micro:bit use this, and its 25 lights
are driven by ten pins.

The dossier, `profiles/nrf52833-gpio-lab-v0/`, is the block's **contract**: 41 registers and 25 rules, 7 of which record something the product specification
leaves open. The model is `crates/semulith-board/src/nrf52833_gpio.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-NRF52833.3`).
