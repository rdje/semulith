# Introduction

`rp2350-pll-lab-v0` is a **PLL** of the RP2350, the microcontroller of the Raspberry Pi Pico 2. A PLL makes a fast clock from a slow one: it multiplies the 12 MHz of the
board's crystal by 125, for example, and divides the result by 10, which gives 150 MHz. The chip has two, one for the system and one for USB.

The dossier, `profiles/rp2350-pll-lab-v0/`, is the block's **contract**: eight registers and 30 rules, 14 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2350_pll.rs`. This book says what the unit is built from and how far to trust it.

## How a program uses it

It lets the PLL out of its reset, sets the factor, powers the oscillator up and waits for the lock. Then it sets the last dividers and powers them up
too. With the crystal of the Pico 2, this makes the 150 MHz of the system:

```c
#define PLL_SYS 0x40050000
#define CLEAR 0x3000                                      /* the place where a 1 clears a bit */
*(volatile unsigned *)PLL_SYS = 1;                        /* CS: the reference, divided by 1 */
*(volatile unsigned *)(PLL_SYS + 8) = 125;                /* FBDIV_INT: 1500 MHz */
*(volatile unsigned *)(PLL_SYS + 4 + CLEAR) = 0x21;       /* PWR: PD and VCOPD */
while (!(*(volatile unsigned *)PLL_SYS >> 31)) {}         /* CS: LOCK */
*(volatile unsigned *)(PLL_SYS + 0xC) = 5 << 16 | 2 << 12; /* PRIM: by 5 and by 2 */
*(volatile unsigned *)(PLL_SYS + 4 + CLEAR) = 8;          /* PWR: POSTDIVPD */
```

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2350.3`).
