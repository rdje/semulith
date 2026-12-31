# Introduction

`rp2350-psm-lab-v0` is the **power-on state machine** of the RP2350, the microcontroller of the Raspberry Pi Pico 2. It lets 25 parts of the chip come
out of reset one after another, from the cold reset of the processors to the processors themselves.

The dossier, `profiles/rp2350-psm-lab-v0/`, is the block's **contract**: four registers and 26 rules, 9 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2350_psm.rs`. This book says what the unit is built from and how far to trust it.

## How a program uses it

It resets the second processor, which then waits in the ROM for a program:

```c
#define PSM 0x40018000
#define PROC1 (1u << 24)                          /* bit 16 in the first Pico */
#define FRCE_OFF (*(volatile unsigned *)(PSM + 0x4))
#define DONE     (*(volatile unsigned *)(PSM + 0xC))
*(volatile unsigned *)(PSM + 0x2004) = PROC1;     /* sets the bit */
while (!(FRCE_OFF & PROC1)) {}
*(volatile unsigned *)(PSM + 0x3004) = PROC1;     /* clears it */
while (!(DONE & PROC1)) {}
```

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2350.3`).
