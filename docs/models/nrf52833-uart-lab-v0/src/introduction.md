# Introduction

`nrf52833-uart-lab-v0` is the **older serial port** (UART) of the nRF52833. A program writes a byte into a register, and the port sends it bit by bit. An event says when the
next byte can follow. In the other direction up to six bytes wait until the program reads them. Programs print their messages this way.

The dossier, `profiles/nrf52833-uart-lab-v0/`, is the block's **contract**: 24 registers and 73 rules, 41 of which record something the product specification
leaves open. The model is `crates/semulith-board/src/nrf52833_uart.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-NRF52833.3`).
