# Introduction

`rp2350-ticks-lab-v0` is the **tick generators** of the RP2350, the microcontroller of the Raspberry Pi Pico 2. Its timers do not count a clock but
*ticks*, usually one each microsecond, so that they stay right when a program changes the speed of the processors. Six generators make these ticks from
the reference clock: for the two timers, the watchdog, the timer of the RISC-V processors, and the SysTick timers of the two Arm processors.

The dossier, `profiles/rp2350-ticks-lab-v0/`, is the block's **contract**: eighteen registers and 20 rules, 9 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/rp2350_ticks.rs`. This book says what the unit is built from and how far to trust it.

## How a program uses it

It writes how many cycles a tick takes, and starts the group. With a reference clock of 12 MHz, for a microsecond at timer 0:

```c
#define TICKS 0x40108000
#define TIMER0 (2 * 0xC)                               /* the third group: PROC0, PROC1, TIMER0, TIMER1, WATCHDOG, RISCV */
*(volatile unsigned *)(TICKS + TIMER0 + 4) = 12;       /* CYCLES */
*(volatile unsigned *)(TICKS + TIMER0) = 1;            /* CTRL: ENABLE */
```

A program for the RISC-V processors does the same with the last group, or `mtime` stands still.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-RP2350.3`).
