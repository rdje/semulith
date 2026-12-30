# Introduction

`rp2040-clocks-lab-v0` is the **clock generators** of the RP2040, the microcontroller of the Raspberry Pi Pico. They make ten clocks from two PLLs, two oscillators and
two pins, and divide them. They also switch the clock of each part of the chip, revive a system clock that has stopped, and measure how fast a clock
is.

The dossier, `profiles/rp2040-clocks-lab-v0/`, is the block's **contract**: 49 registers and 51 rules, 24 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2040_clocks.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2040.3`).
