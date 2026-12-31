# Introduction

`nrf52833-saadc-lab-v0` is the **analog-to-digital converter** of the nRF52833, the chip of the micro:bit V2. It is called SAADC. It turns a voltage at a pin into a number:
how far a knob is turned, how bright it is, how loud. A program names up to eight channels, each with its input, its gain and its reference. The converter
writes the results to the memory without the processor.

A channel can also take the difference of two pins, or an average of up to 256 conversions. It can tell when a voltage leaves a range. A timer of its own can
take samples at a steady rate.

The dossier, `profiles/nrf52833-saadc-lab-v0/`, is the block's **contract**: 69 registers and 72 rules, 35 of which record something the product specification
leaves open. The model is `crates/semulith-board/src/nrf52833_saadc.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** The chip as a whole has it (`MCU-NRF52833.3`), and with it the board micro:bit V2.
