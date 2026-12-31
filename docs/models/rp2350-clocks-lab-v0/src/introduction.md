# Introduction

`rp2350-clocks-lab-v0` is the **clock generators** of the RP2350, the microcontroller of the Raspberry Pi Pico 2. They make ten clocks from two PLLs, three oscillators
and two pins, and divide them. They also switch the clock of each part of the chip, revive a system clock that has stopped, and measure how fast a
clock is.

The dossier, `profiles/rp2350-clocks-lab-v0/`, is the block's **contract**: 53 registers and 56 rules, 26 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2350_clocks.rs`. This book says what the unit is built from and how far to trust it.

## How a program uses it

It lets the reference clock run from the crystal, and the system clock from its PLL once that has locked. A source must not change while the system
clock runs from it, so the program goes to the reference clock first and comes back:

```c
#define CLOCKS 0x40010000
#define R(offset) (*(volatile unsigned *)(CLOCKS + (offset)))
#define CLEAR 0x3000                      /* the place where a 1 clears a bit */
#define SET 0x2000                        /* and the one where it sets one */
R(0x30) = 2;                              /* CLK_REF_CTRL: the crystal */
while (R(0x38) != 4) {}                   /* CLK_REF_SELECTED */
R(0x3C + CLEAR) = 1;                      /* CLK_SYS_CTRL: the reference clock */
while (R(0x44) != 1) {}                   /* CLK_SYS_SELECTED */
R(0x3C + CLEAR) = 0xE0;                   /* the auxiliary source: the PLL of the system */
R(0x3C + SET) = 1;                        /* and to it */
while (R(0x44) != 2) {}
R(0x48) = 0x800;                          /* CLK_PERI_CTRL: the serial ports, from the system clock */
```

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2350.3`).
