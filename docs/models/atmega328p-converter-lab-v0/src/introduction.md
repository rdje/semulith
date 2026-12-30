# Introduction

`atmega328p-converter-lab-v0` is the **analog-to-digital converter** of the ATmega328P, the microcontroller of the Arduino UNO: what `analogRead` uses. It turns a voltage at one
of eight pins into a number from 0 to 1023. With the usual clock that takes 104 microseconds.

The dossier, `profiles/atmega328p-converter-lab-v0/`, is the block's **contract**: three registers and 37 rules, 10 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/atmega328p_converter.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-AVR.3`).
