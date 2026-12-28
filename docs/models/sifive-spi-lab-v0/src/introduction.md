# Introduction

`sifive-spi-lab-v0` is a **serial interface** of SiFive's FE310-G002, a small RISC-V microcontroller. With a clock, a line in each direction and a pin
that selects a device, it talks to sensors, displays and memories. The first of the chip's three is special: it reads a flash memory by
itself, and a program can run from there as if it were ordinary memory. This is how the chip starts.

The dossier, `profiles/sifive-spi-lab-v0/`, is the block's **contract**: eighteen registers and 54 rules, 20 of which record something the
manual leaves open. The model is `crates/semulith-board/src/spi.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-FE310.3`), which has three.
