# Introduction

`atmega328p-prescaler-lab-v0` is the **prescaler** that timers 0 and 1 of the ATmega328P share. At 16 MHz a timer of 8 bits that counted every cycle would
be full after 16 microseconds. The prescaler lets it count every 8th, 64th, 256th or 1024th cycle. A timer can also count the edges of a pin.

The dossier, `profiles/atmega328p-prescaler-lab-v0/`, is the block's **contract**: one register and 18 rules, 3 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/atmega328p_prescaler.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-AVR.3`).
