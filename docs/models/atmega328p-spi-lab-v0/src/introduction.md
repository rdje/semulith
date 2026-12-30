# Introduction

`atmega328p-spi-lab-v0` is the **SPI port** of the ATmega328P, the microcontroller of the Arduino UNO. Memory cards, displays and many sensors are connected this
way. One chip gives the clock, and with every period of it a bit goes in each direction. At its fastest a byte takes 16 cycles.

The dossier, `profiles/atmega328p-spi-lab-v0/`, is the block's **contract**: three registers and 35 rules, 13 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/atmega328p_spi.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-AVR.3`).
