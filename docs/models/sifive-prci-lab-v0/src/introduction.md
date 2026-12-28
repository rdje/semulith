# Introduction

`sifive-prci-lab-v0` is the **clock generator** of SiFive's FE310-G002, a small RISC-V microcontroller. After a reset the chip runs from an oscillator
on its own silicon, whose speed is only roughly known. A program that wants an exact or a fast clock switches to a crystal, and to a PLL
that multiplies it.

The dossier, `profiles/sifive-prci-lab-v0/`, is the block's **contract**: five registers and 25 rules, 13 of which record something the manual
leaves open. The model is `crates/semulith-board/src/prci.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-FE310.3`).
