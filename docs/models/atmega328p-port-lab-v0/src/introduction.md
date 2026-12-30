# Introduction

`atmega328p-port-lab-v0` is a **port** of the ATmega328P, the microcontroller of the Arduino UNO: up to eight pins. A program makes each one an output or an
input, sets its level or its pull-up, and reads how it stands.

The dossier, `profiles/atmega328p-port-lab-v0/`, is the block's **contract**: three registers and 23 rules, 4 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/atmega328p_port.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-AVR.3`).
