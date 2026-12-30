# Introduction

`lsm303agr-lab-v0` is the **LSM303AGR** of STMicroelectronics, the sensor for movement and direction on the micro:bit V2. One half of it feels acceleration,
and so it knows which side of the board is up and whether somebody shakes it. The other half feels the magnetic field, as a compass does.

The dossier, `profiles/lsm303agr-lab-v0/`, is the part's **contract**: 59 registers and 85 rules, 30 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/lsm303agr.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the micro:bit V2 (`MCU-NRF52833.4`).

## What a program does with it

1. It sends the address 0x19, the number of `CTRL_REG1_A` and the value 0x57: a hundred sets in a second.
2. It reads `STATUS_REG_A` until its bit for a new set is 1, or it waits for the pin.
3. It reads six bytes from `OUT_X_L_A` on. The value 0x4000 is one g in the narrowest range.

The magnetic half works in the same way at the address 0x1e. A value of 100 is 150 thousandths of a gauss there.
