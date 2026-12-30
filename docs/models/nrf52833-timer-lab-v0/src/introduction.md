# Introduction

`nrf52833-timer-lab-v0` is a **timer** (TIMER) of the nRF52833, the chip of the micro:bit V2: a counter that goes on by itself, or by a task of a program or of another
device. A program cannot read the counter. It asks for a copy in one of up to six registers, or it writes a value there and gets an event when
the counter arrives.

The dossier, `profiles/nrf52833-timer-lab-v0/`, is the block's **contract**: 29 registers and 37 rules, 13 of which record something the product specification
leaves open. The model is `crates/semulith-board/src/nrf52833_timer.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-NRF52833.3`).
