# Introduction

`rp2350-bootram-lab-v0` is the **boot RAM** of the RP2350, the microcontroller of the Raspberry Pi Pico 2: 1024 bytes of memory for the program in the chip's ROM. Behind
the memory stand eight locks, and two words whose bits can be set and not cleared.

The dossier, `profiles/rp2350-bootram-lab-v0/`, is the block's **contract**: eleven registers and 20 rules, 8 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2350_bootram.rs`. This book says what the unit is built from and how far to trust it.

## How a program uses it

It takes the lock of the flash memory, lets the ROM work on the flash, and gives the lock back:

```c
#define BOOTRAM 0x400E0000
#define LOCK(n) (*(volatile unsigned *)(BOOTRAM + 0x80C + 4 * (n)))
(void)LOCK(7);                            /* from now on the ROM asks for locks */
while (LOCK(1) == 0) {}                   /* a read takes it, or gives 0 */
/* ... a function of the ROM that writes the flash memory ... */
LOCK(1) = 0;                              /* any write releases it */
```

A program should leave the memory alone, because the functions of the ROM keep their data there.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2350.3`).
