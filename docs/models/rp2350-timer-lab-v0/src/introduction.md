# Introduction

`rp2350-timer-lab-v0` is a **timer** of the RP2350, the microcontroller of the Raspberry Pi Pico 2: a counter of 64 bits that takes one step in a microsecond, and
four alarms. The chip has two. A program can read the counter in two ways, and only one of them is safe when both processors do it.

The dossier, `profiles/rp2350-timer-lab-v0/`, is the block's **contract**: 19 registers and 37 rules, 13 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2350_timer.rs`. This book says what the unit is built from and how far to trust it.

## How a program uses it

It asks for an interrupt in a millisecond, and reads the whole time in the way that is safe for two processors:

```c
#define TIMER0 0x400B0000
#define REG(at) (*(volatile unsigned *)(TIMER0 + (at)))
REG(0x40) = 1;                            /* INTE: the first alarm interrupts */
REG(0x10) = REG(0x28) + 1000;             /* ALARM0: TIMERAWL and a thousand microseconds */
unsigned high, low;
do { high = REG(0x24); low = REG(0x28); } while (high != REG(0x24));
```

The interrupt program clears the alarm with `REG(0x3C) = 1`. The timer counts only once the tick generator for it runs, which is another block.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2350.3`).
