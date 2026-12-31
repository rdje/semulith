# Introduction

`nrf52833-mwu-lab-v0` is the **memory watch unit** (MWU) of the nRF52833, the chip of the micro:bit V2. A program names an area of the memory, or some of the devices,
and the unit makes an event as soon as the processor writes or reads there. If the event requests an interrupt, a program learns at once who has
touched what it should not touch.

The unit does not prevent the access. It only tells of it, two cycles later. Nordic's library for the radio watches its own memory and devices in this way,
with the interrupt that no program can mask.

The dossier, `profiles/nrf52833-mwu-lab-v0/`, is the block's **contract**: 39 registers and 38 rules, 11 of which record something the product specification
leaves open. The model is `crates/semulith-board/src/nrf52833_mwu.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** The chip as a whole has it (`MCU-NRF52833.3`), and with it the board micro:bit V2.
