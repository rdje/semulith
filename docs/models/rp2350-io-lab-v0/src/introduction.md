# Introduction

`rp2350-io-lab-v0` is the **functions of the pins** of the RP2350, the microcontroller of the Raspberry Pi Pico 2. A device of the chip has no pin of its own. A
program chooses for each of 48 pins which device has it, and there are two more for USB and six for the flash memory. On the way a signal can be
inverted or forced, and each pin can interrupt a processor.

The dossier, `profiles/rp2350-io-lab-v0/`, is the block's **contract**: 200 registers and 32 rules, 10 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2350_io.rs`. This book says what the unit is built from and how far to trust it.

## How a program uses it

It gives the pin 25, where the Pico 2 has its light, to the processors, and the pins 0 and 1 to the first serial port. The latches of the three pads
have to be opened too, which the [pads](../../rp2350-pads-lab-v0/src/introduction.md) explain:

```c
#define IO 0x40028000
#define CTRL(pin) (*(volatile unsigned *)(IO + 8 * (pin) + 4))
CTRL(25) = 5;                             /* the block of the processors, SIO */
CTRL(0) = 2;                              /* UART0 TX */
CTRL(1) = 2;                              /* UART0 RX */
```

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2350.3`).
