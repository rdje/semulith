# Introduction

`rp2040-usb-lab-v0` is the **USB controller** of the RP2040, the microcontroller of the Raspberry Pi Pico, in its part as a device. A computer at the other end
of the cable sends packets, and the controller answers them with what a program has put in a memory that both use.

The dossier, `profiles/rp2040-usb-lab-v0/`, is the block's **contract**: 38 registers and 94 rules, 38 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2040_usb.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2040.3`).
