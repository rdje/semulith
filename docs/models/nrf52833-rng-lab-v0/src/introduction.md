# Introduction

`nrf52833-rng-lab-v0` is the **random number generator** (RNG) of the nRF52833, the chip of the micro:bit V2. A program starts it, and then a new number of eight bits comes
every 30 microseconds, or every 120 if the program wants a correction that makes 0 and 1 equally likely.

> **The numbers of the model are not secret.** The chip makes them from thermal noise. The model makes them from a seed, so that a run can be
> repeated exactly. A key or a password that a program makes on the model can be computed by anybody who knows the seed.

The dossier, `profiles/nrf52833-rng-lab-v0/`, is the block's **contract**: 8 registers and 29 rules, 13 of which record something the product specification
leaves open. The model is `crates/semulith-board/src/nrf52833_rng.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-NRF52833.3`).
