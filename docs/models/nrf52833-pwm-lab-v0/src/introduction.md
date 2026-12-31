# Introduction

`nrf52833-pwm-lab-v0` is a **pulse unit** of the nRF52833, the chip of the micro:bit V2. It is called PWM, for pulse width modulation. It makes a pin high for a part
of each period, and low for the rest. A light looks half as bright then, a servo turns to an angle, and a loudspeaker sounds.

The program puts a row of values into the memory. The unit takes one after the other by itself, each for one period or for more. It can play two rows in turn as
often as it is told, and say when it is done. The chip has four such units with four pins each.

The dossier, `profiles/nrf52833-pwm-lab-v0/`, is the block's **contract**: 32 registers and 64 rules, 23 of which record something the product specification
leaves open. The model is `crates/semulith-board/src/nrf52833_pwm.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** The chip as a whole has it (`MCU-NRF52833.3`), and with it the board micro:bit V2.
