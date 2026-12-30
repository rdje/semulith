# Introduction

`atmega328p-timer1-lab-v0` is **timer 1** of the ATmega328P, the microcontroller of the Arduino UNO: a counter of sixteen bits. It does what timer 0 does,
more finely: a servo motor, for example, wants a pulse of 1 to 2 milliseconds every 20 milliseconds. It can also write down its own count at the moment in which a signal
changes, and with that a program measures how long a pulse was.

The dossier, `profiles/atmega328p-timer1-lab-v0/`, is the block's **contract**: thirteen registers and 52 rules, 10 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/atmega328p_timer1.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-AVR.3`).
