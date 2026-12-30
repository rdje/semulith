# Introduction

`atmega328p-timer2-lab-v0` is **timer 2** of the ATmega328P, the microcontroller of the Arduino UNO. It counts, compares and makes pulses like timer 0. What it can do beside
that is to run on a watch crystal of 32,768 Hz: with the rate 128 it goes round once in a second, also while the rest of the chip sleeps, and wakes it for a moment to
count the second.

The dossier, `profiles/atmega328p-timer2-lab-v0/`, is the block's **contract**: eight registers and 29 rules, 7 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/atmega328p_timer2.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-AVR.3`).
