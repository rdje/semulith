# Introduction

`nrf52833-radio-lab-v0` is the **radio** of the nRF52833, the chip of the micro:bit V2. It sends and receives packets on 2.4 GHz. The program puts the bytes into the memory and says how a packet is
built. The radio adds the address and a checksum, sends all of it bit for bit, and tells of each step with an event.

The model has the four modes that most programs use: 1 and 2 Mbps, in Nordic's own way and in that of Bluetooth Low Energy. Two radios side by side hear each other. What stands between
them can weaken a signal, or lose a bit.

The dossier, `profiles/nrf52833-radio-lab-v0/`, is the block's **contract**: 1 registers and 107 rules, 40 of which record something the product specification
leaves open. The model is `crates/semulith-board/src/nrf52833_radio.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** The chip as a whole has it (`MCU-NRF52833.3`), and with it the board micro:bit V2.
