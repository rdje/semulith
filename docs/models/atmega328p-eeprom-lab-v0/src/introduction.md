# Introduction

`atmega328p-eeprom-lab-v0` is the **EEPROM** of the ATmega328P, the microcontroller of the Arduino UNO: 1024 bytes that stay when the supply goes. A program keeps its settings
there. To read a byte takes four cycles. To write one takes 3.3 milliseconds, in which the program can do something else.

The dossier, `profiles/atmega328p-eeprom-lab-v0/`, is the block's **contract**: five registers and 37 rules, 14 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/atmega328p_eeprom.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-AVR.3`).
