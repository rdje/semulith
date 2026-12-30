# Introduction

`atmega328p-exint-lab-v0` holds the **external interrupts** of the ATmega328P, the microcontroller of the Arduino UNO. A button at a pin can interrupt the
program, or wake the chip from its sleep. Two lines, INT0 and INT1, each have an interrupt of their own, for an edge or for a low level. And 23
pins, these two among them, share three interrupts, which come when any of the chosen pins changes.

The dossier, `profiles/atmega328p-exint-lab-v0/`, is the block's **contract**: eight registers and 27 rules, 6 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/atmega328p_exint.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-AVR.3`).
