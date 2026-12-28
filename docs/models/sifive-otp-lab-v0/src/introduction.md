# Introduction

`sifive-otp-lab-v0` is the **memory that is programmed once** of SiFive's FE310-G002, a small RISC-V microcontroller. Its 8 KiB hold zeros when the
chip leaves the factory. A program can turn each bit into a 1, one after the other and with pulses of 50 microseconds, and nothing
turns it back. The chip can be wired so that it starts from here.

The dossier, `profiles/sifive-otp-lab-v0/`, is the block's **contract**: fourteen registers and 28 rules, 17 of which record something the
manual leaves open. The model is `crates/semulith-board/src/otp.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-FE310.3`).
