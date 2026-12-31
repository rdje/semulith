# Introduction

`nrf52833-spim-lab-v0` is an **SPI master** of the nRF52833, the chip of the micro:bit V2. SPI is a way to talk to another chip over a few wires. The master makes a clock. With each beat of it
one bit goes out and one comes in.

The program puts the bytes that go out into the memory and says where those that come in shall go. The master does the rest by itself and says when it is done. It can hold the
transaction back, stop it, or begin the next one at once. The chip has four such masters. One of them is faster than the others, and selects the other device by itself.

The dossier, `profiles/nrf52833-spim-lab-v0/`, is the block's **contract**: 34 registers and 79 rules, 41 of which record something the product specification
leaves open. The model is `crates/semulith-board/src/nrf52833_spim.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** The chip as a whole has it (`MCU-NRF52833.3`), and with it the board micro:bit V2.
