# Introduction

`rp2350-sio-lab-v0` is the **block that both processors** of the RP2350 reach in one cycle; the data sheet calls it SIO. The RP2350 is the microcontroller of
the Raspberry Pi Pico 2. The block has what they share: the pins of the chip, 32 locks, a mailbox and eight bells in each direction, and a timer. It
also has two interpolators for each of them, small units that turn, mask and add.

The dossier, `profiles/rp2350-sio-lab-v0/`, is the block's **contract**: 98 registers and 72 rules, 16 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2350_sio.rs`. This book says what the unit is built from and how far to trust it.

## How a program uses it

It switches the light of a Pico 2 on, and has the timer interrupt this processor in 1000 ticks:

```c
#define SIO 0xD0000000
#define REG(at) (*(volatile unsigned *)(SIO + (at)))
REG(0x38) = 1 << 25;                      /* GPIO_OE_SET: drive the pin 25 */
REG(0x18) = 1 << 25;                      /* GPIO_OUT_SET: high */
unsigned now = REG(0x1B0);                /* MTIME, whose upper half is still 0 here */
REG(0x1B8) = 0xFFFFFFFF;                  /* MTIMECMP: first a time that never comes */
REG(0x1BC) = 0;                           /* MTIMECMPH */
REG(0x1B8) = now + 1000;
```

A program for the RP2040 has other offsets for the pins, and sets a wrong register here. The pin also needs its function and its pad, which are other blocks,
and the timer needs its ticks.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2350.3`).
