# Introduction

`nrf52833-egu-lab-v0` is an **event generator** (EGU) of the nRF52833, the chip of the micro:bit V2. A program, or another device through the interconnect, starts
one of its sixteen tasks, and the event with the same number happens. If that event may interrupt, the processor gets an interrupt with the
priority of this device. Programs use it to put off work from an urgent interrupt to a less urgent one.

The dossier, `profiles/nrf52833-egu-lab-v0/`, is the block's **contract**: 35 registers and 17 rules, 7 of which record something the product specification
leaves open. The model is `crates/semulith-board/src/nrf52833_egu.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-NRF52833.3`).
