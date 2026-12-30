# Introduction

`atmega328p-flash-lab-v0` is the **program memory** of the ATmega328P, the microcontroller of the Arduino UNO, with all that a boot loader needs. When a new sketch is
loaded into an Arduino UNO, a small program at the end of this memory receives it over the serial port and writes it, page by page.

The dossier, `profiles/atmega328p-flash-lab-v0/`, is the block's **contract**: three registers and 40 rules, 11 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/atmega328p_flash.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-AVR.3`).
