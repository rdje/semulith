# Introduction

`rp2350-watchdog-lab-v0` is the **watchdog** of the RP2350, the microcontroller of the Raspberry Pi Pico 2. It counts down in microseconds, and resets the chip at 0. A
program that works writes a new number before that.

The dossier, `profiles/rp2350-watchdog-lab-v0/`, is the block's **contract**: eleven registers and 27 rules, 9 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2350_watchdog.rs`. This book says what the unit is built from and how far to trust it.

## How a program uses it

It gives itself a tenth of a second for each round of its loop:

```c
#define WATCHDOG 0x400D8000
#define SET 0x2000                                        /* the place where a 1 sets a bit */
*(volatile unsigned *)(WATCHDOG + 4) = 100000;            /* LOAD: 100 milliseconds */
*(volatile unsigned *)(WATCHDOG + SET) = 1 << 30;         /* CTRL: ENABLE */
for (;;) {
    work();
    *(volatile unsigned *)(WATCHDOG + 4) = 100000;        /* in time */
}
```

Before that, it chooses in the power-on state machine what a reset reaches, and starts the tick generator for the watchdog. Both are other blocks. A
program for the first Pico loads twice the number, because a tick takes two there: here that gives it twice the time.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2350.3`).
