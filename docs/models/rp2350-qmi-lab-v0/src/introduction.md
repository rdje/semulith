# Introduction

`rp2350-qmi-lab-v0` is the **flash interface** of the RP2350, the microcontroller of the Raspberry Pi Pico 2. The chip has no flash memory of its own. Its
programs are in a small part beside it, and come in over four data lines. A second memory can hang on the same lines.

The dossier, `profiles/rp2350-qmi-lab-v0/`, is the block's **contract**: 21 registers and 56 rules, 15 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2350_qmi.rs`. This book says what the unit is built from and how far to trust it.

## How a program uses it

## How a program uses it

It asks the memory for its status. Code that does this has to be in the RAM, because the window gives errors meanwhile:

```c
#define QMI 0x400D0000
#define DIRECT_CSR (*(volatile unsigned *)(QMI + 0x0))
#define DIRECT_TX  (*(volatile unsigned *)(QMI + 0x4))
#define DIRECT_RX  (*(volatile unsigned *)(QMI + 0x8))
DIRECT_CSR = 6u << 22 | 1u << 6 | 1;       /* a slow clock, the first memory, on */
DIRECT_TX = 1u << 20 | 0x05;               /* the command, without an answer */
DIRECT_TX = 0;                             /* a byte for the answer */
while (DIRECT_CSR & 2) {}                  /* busy */
unsigned status = DIRECT_RX;
DIRECT_CSR = 6u << 22;                     /* off: the window works again */
```

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2350.3`).
