# Introduction

`sifive-pwm-lab-v0` is a **pulse-width modulator** of SiFive's FE310-G002, a small RISC-V microcontroller. It switches an output on and off so
fast that a lamp looks dimmed. A counter runs, and an output is on while the count is above a value. It can also interrupt at a fixed
rate, or give one pulse of an exact length.

The dossier, `profiles/sifive-pwm-lab-v0/`, is the block's **contract**: seven registers and 24 rules, 7 of which record something the
manual leaves open. The model is `crates/semulith-board/src/pwm.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-FE310.3`), which has three.
