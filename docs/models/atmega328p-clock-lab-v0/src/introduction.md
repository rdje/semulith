# Introduction

`atmega328p-clock-lab-v0` is **the clock** of the ATmega328P, the microcontroller of the Arduino UNO, with everything that stops it. Fuses choose where the clock comes from. A
program can divide it, shut single modules, or put the chip to sleep in six ways, from a short pause of the processor to a state in which only a pin, the two
wires or the watchdog can wake it. A battery then lasts for years.

The dossier, `profiles/atmega328p-clock-lab-v0/`, is the block's **contract**: five registers and 45 rules, 12 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/atmega328p_clock.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-AVR.3`).
