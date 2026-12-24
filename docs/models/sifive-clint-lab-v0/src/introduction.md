# Introduction

`sifive-clint-lab-v0` is SiFive's **core-local interruptor**, the CLINT: the block that gives each hart its timer interrupt and its
software interrupt. It is `clint0` of [`virtboard-lab-v0`](../../virtboard-lab-v0/src/introduction.md), and holds that machine's one clock.

The dossier, `profiles/sifive-clint-lab-v0/`, is the block's **contract**: three kinds of register and 18 rules, six of which record something
the sources leave open, for a board to decide. The model is `crates/semulith-board/src/clint.rs`. This book says what the unit is
built from and how far to trust it.

> **Status: experimental.** The unit has the status of the board that composes it.
