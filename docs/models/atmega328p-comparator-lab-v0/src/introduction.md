# Introduction

`atmega328p-comparator-lab-v0` is the **analog comparator** of the ATmega328P, the microcontroller of the Arduino UNO. It says which of two voltages is the higher one. A program
uses it to learn that a battery runs low, or when a wave crosses a level. Timer 1 can note the time of that by itself.

The dossier, `profiles/atmega328p-comparator-lab-v0/`, is the block's **contract**: two registers and 20 rules, 7 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/atmega328p_comparator.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-AVR.3`).
