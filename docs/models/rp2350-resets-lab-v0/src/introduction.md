# Introduction

`rp2350-resets-lab-v0` is the **reset controller** of the RP2350, the microcontroller of the Raspberry Pi Pico 2. After a power-up most of the chip stands
still: the pins, the timers, the serial ports and other parts, 29 in all, are held in reset, and a program lets go what it needs.

The dossier, `profiles/rp2350-resets-lab-v0/`, is the block's **contract**: three registers and 17 rules, 7 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2350_resets.rs`. This book says what the unit is built from and how far to trust it.

## How a program uses it

It clears the bit of a part in `RESET`, and waits until the same bit is set in `RESET_DONE`. For the pins and the first serial port:

```c
#define CLEAR 0x3000                                   /* the place where a 1 clears a bit */
#define RESETS 0x40020000
#define PARTS (1u << 6 | 1u << 9 | 1u << 26)           /* IO_BANK0, PADS_BANK0, UART0 */
*(volatile unsigned *)(RESETS + CLEAR) = PARTS;
while ((*(volatile unsigned *)(RESETS + 8) & PARTS) != PARTS) {}
```

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2350.3`).
