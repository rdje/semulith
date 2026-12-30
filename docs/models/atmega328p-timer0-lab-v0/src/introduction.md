# Introduction

`atmega328p-timer0-lab-v0` is **timer 0** of the ATmega328P, the microcontroller of the Arduino UNO: a counter of eight bits. It interrupts the program at
times that the program chooses, and makes pulses of a chosen width at two pins. With such pulses a lamp glows at half its brightness, or a motor turns at
half its speed.

The dossier, `profiles/atmega328p-timer0-lab-v0/`, is the block's **contract**: seven registers and 38 rules, 8 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/atmega328p_timer0.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-AVR.3`).
