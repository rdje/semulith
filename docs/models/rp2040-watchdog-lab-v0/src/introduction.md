# Introduction

`rp2040-watchdog-lab-v0` is the **watchdog** of the RP2040, the microcontroller of the Raspberry Pi Pico. It counts down, and resets the chip at 0. A program that works writes
a new number before that. The same block divides the reference clock into microseconds for the timer.

The dossier, `profiles/rp2040-watchdog-lab-v0/`, is the block's **contract**: twelve registers and 32 rules, 11 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2040_watchdog.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2040.3`).
