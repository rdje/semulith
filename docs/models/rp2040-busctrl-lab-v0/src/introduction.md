# Introduction

`rp2040-busctrl-lab-v0` is the **arbiters of the bus** of the RP2040, the microcontroller of the Raspberry Pi Pico. Two processors and a DMA controller share ten
ports. The arbiters say who comes first, and four counters measure how often somebody had to wait.

The dossier, `profiles/rp2040-busctrl-lab-v0/`, is the block's **contract**: ten registers and 24 rules, 9 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2040_busctrl.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2040.3`).
