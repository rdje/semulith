# Introduction

`rp2040-sio-lab-v0` is the **block that both processors** of the RP2040 reach in one cycle; the data sheet calls it SIO. It has what they share: the pins of the
chip, 32 locks, and a mailbox in each direction. It also has what each of them has for itself: a divider, because the Cortex-M0+ has no
instruction to divide, and two interpolators, small units that shift, mask and add.

The dossier, `profiles/rp2040-sio-lab-v0/`, is the block's **contract**: 94 registers and 60 rules, 15 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2040_sio.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2040.3`).
