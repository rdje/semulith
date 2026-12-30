# Introduction

`atmega328p-reset-lab-v0` is what **resets** the ATmega328P, the microcontroller of the Arduino UNO: the supply when it comes or falls too low, the button at the pin RESET,
and the watchdog. The watchdog is a timer with a clock of its own. A program has to restart it now and then. If the program hangs, the watchdog starts it
anew, after 16 milliseconds at the earliest and 8 seconds at the latest.

The dossier, `profiles/atmega328p-reset-lab-v0/`, is the block's **contract**: two registers and 36 rules, 10 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/atmega328p_reset.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-AVR.3`).
