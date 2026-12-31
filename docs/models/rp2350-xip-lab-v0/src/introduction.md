# Introduction

`rp2350-xip-lab-v0` is the **cache of the external memories** of the RP2350, the microcontroller of the Raspberry Pi Pico 2. A program runs from a
memory beside the chip, over a few wires. The cache keeps 16 KiB of it, so that most instructions come at once.

The dossier, `profiles/rp2350-xip-lab-v0/`, is the block's **contract**: seven registers and 68 rules, 19 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2350_xip.rs`. This book says what the unit is built from and how far to trust it.

## How a program uses it

## How a program uses it

It has changed the flash memory at `place`, an address from `0x10000000` on, and makes the old line invalid:

```c
#define INVALIDATE_ADDRESS 2
*(volatile unsigned char *)(place + 0x08000000 + INVALIDATE_ADDRESS) = 0;
```

It writes back all changed lines. Because of the chip's fault it names addresses that no memory has:

```c
#define CLEAN_SET_WAY 1
for (unsigned line = 0; line < 0x4000; line += 8)
    *(volatile unsigned char *)(0x1BFFC000 + line + CLEAN_SET_WAY) = 0;
```

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2350.3`).
