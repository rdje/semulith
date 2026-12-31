# Introduction

`rp2350-xosc-lab-v0` is the **crystal oscillator** of the RP2350, the microcontroller of the Raspberry Pi Pico 2. It drives a crystal beside the chip, waits until the
crystal swings well, and then gives a clock that is more exact than anything on the chip itself. The PLLs multiply this clock.

The dossier, `profiles/rp2350-xosc-lab-v0/`, is the block's **contract**: five registers and 36 rules, 14 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2350_xosc.rs`. This book says what the unit is built from and how far to trust it.

## How a program uses it

It says how fast the crystal is and how long the delay shall be, switches the oscillator on, and waits. With a crystal of 12 MHz, as on the Pico 2:

```c
#define XOSC 0x40048000
#define SET 0x2000                                     /* the place where a 1 sets a bit */
*(volatile unsigned *)XOSC = 0xAA0;                    /* CTRL: 1 to 15 MHz */
*(volatile unsigned *)(XOSC + 0xC) = 47;               /* STARTUP: 47 times 256 swings, a millisecond */
*(volatile unsigned *)(XOSC + SET) = 0xFAB << 12;      /* CTRL: ENABLE */
while (!(*(volatile unsigned *)(XOSC + 4) >> 31)) {}   /* STATUS: STABLE */
```

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2350.3`).
