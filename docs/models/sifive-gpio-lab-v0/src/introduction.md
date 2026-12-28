# Introduction

`sifive-gpio-lab-v0` is the block of **pins** of SiFive's FE310-G002, a small RISC-V microcontroller. A program switches lights with it, reads
buttons, and is interrupted when a pin changes. It can also give a pin away, to a device of the chip such as the serial port.

The dossier, `profiles/sifive-gpio-lab-v0/`, is the block's **contract**: seventeen registers and 25 rules, 7 of which record something the
manual leaves open. The model is `crates/semulith-board/src/gpio.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-FE310.3`).
