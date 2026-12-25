# Introduction

`riscv-plic-lab-v0` is RISC-V's **platform-level interrupt controller**, the PLIC: the block that brings the interrupts of a machine's
devices to its harts. It decides which device comes first, and lets one hart at a time serve it.

The dossier, `profiles/riscv-plic-lab-v0/`, is the block's **contract**: five kinds of register and 30 rules, thirteen of which record
something the specification leaves open, for a board to decide. The model is `crates/semulith-board/src/plic.rs`. This book says what the
unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the machine with a disk (`P7-COMPUTER`).
