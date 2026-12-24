# Introduction

`sifive-test-lab-v0` is the **test finisher**: a device with one register, by which a program ends its own run and says how it went. It is `test0`
of [`virtboard-lab-v0`](../../virtboard-lab-v0/src/introduction.md). QEMU's RISC-V machine has one. No real board does.

The dossier, `profiles/sifive-test-lab-v0/`, is the device's **contract**: 13 rules, three of which record something the source leaves
open, for a board to decide. The model is `crates/semulith-board/src/finisher.rs`. This book says what the unit is built from and how far
to trust it.

> **Status: experimental.** The unit has the status of the board that composes it.
