# Introduction

`rp2040-uart-lab-v0` is the **serial port** of the RP2040, the microcontroller of the Raspberry Pi Pico. The chip has two. Each is Arm's PrimeCell UART,
the PL011, which many other chips have too. It sends characters bit by bit on one wire and hears them on another.

The dossier, `profiles/rp2040-uart-lab-v0/`, is the block's **contract**: 22 registers and 79 rules, 31 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2040_uart.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2040.3`).
