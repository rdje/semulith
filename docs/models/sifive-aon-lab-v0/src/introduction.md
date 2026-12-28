# Introduction

`sifive-aon-lab-v0` is the **always-on domain** of SiFive's FE310-G002, a small RISC-V microcontroller. The rest of the chip can be switched
off to save power. This part cannot: it counts the time, keeps sixteen words, watches a pin, and switches the rest on again.

It also holds the watchdog, which resets the chip when a program has stopped feeding it, and it knows why the chip was last reset.

The dossier, `profiles/sifive-aon-lab-v0/`, is the block's **contract**: 51 registers and 48 rules, 20 of which record something the
manual leaves open. The model is `crates/semulith-board/src/aon.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-FE310.3`).
