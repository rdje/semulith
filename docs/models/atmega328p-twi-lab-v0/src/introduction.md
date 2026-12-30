# Introduction

`atmega328p-twi-lab-v0` is the **two-wire serial interface** of the ATmega328P, the microcontroller of the Arduino UNO: what its library `Wire` uses, and what other makers
call I2C. Sensors, clocks, memories and displays are connected to such a bus. The model works at the level of the two wires, so several chips can share one, and
more than one of them can be a master.

The dossier, `profiles/atmega328p-twi-lab-v0/`, is the block's **contract**: four registers and 54 rules, 14 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/atmega328p_twi.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-AVR.3`).
