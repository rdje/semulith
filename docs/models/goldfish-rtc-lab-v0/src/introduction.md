# Introduction

`goldfish-rtc-lab-v0` is the **goldfish real-time clock**, a small device that QEMU's RISC-V machine has beside its timer. It knows the date, in nanoseconds since
the beginning of 1970, and it can interrupt the processor at a given time.

The dossier, `profiles/goldfish-rtc-lab-v0/`, is the clock's **contract**: eight registers and 29 rules, 6 of which record something that its source leaves
open or to the machine. The model is `crates/semulith-board/src/goldfish.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** The clock is no real part. It was made up for an emulator, and an emulator's code is its only full description.
