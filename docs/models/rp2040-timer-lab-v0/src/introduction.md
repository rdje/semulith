# Introduction

`rp2040-timer-lab-v0` is the **timer** of the RP2040, the microcontroller of the Raspberry Pi Pico: a counter of 64 bits that takes one step in a microsecond, and four
alarms. A program can read the counter in two ways, and only one of them is safe when both processors do it.

The dossier, `profiles/rp2040-timer-lab-v0/`, is the block's **contract**: 17 registers and 32 rules, 11 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2040_timer.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2040.3`).
