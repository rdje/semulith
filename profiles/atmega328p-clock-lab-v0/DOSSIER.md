# DOSSIER — `atmega328p-clock-lab-v0` (EXPERIMENTAL)

**The clock and the ways to sleep** of Microchip's ATmega328P, the microcontroller of the Arduino UNO. Opened by `MCU-AVR.2` (`2026-12-30`,
[`docs/tasks/MCU-AVR.md`](../../docs/tasks/MCU-AVR.md)): how long a cycle
is, what still runs while the chip sleeps, and how long it needs to wake up.

## The block

Addresses among the data. IN and OUT reach `SMCR` and `MCUCR`, at `0x20` less.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x053` | `smcr` | chooses the way to sleep, and allows it |
| `0x055` | `mcucr` | the supply in the sleep, all pull-ups, and the place of the vectors |
| `0x061` | `clkpr` | divides the clock |
| `0x064` | `prr` | shuts modules |
| `0x066` | `osccal` | calibrates the oscillator inside |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/atmega328p_clock.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/atmega328p_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `SOURCE-RESERVED` | CKSEL at 1 | gives the chip no clock |
| `START-RESERVED` | SUT at 3 without a fast crystal | is the longest delay |
| `DIVIDE-RESERVED` | 9 to 15 in CLKPS | read back, and the clock stays as it was |
| `DIVIDE-TIME` | when the new division holds | after one cycle of the old length and one of the new |
| `DIVIDE-BOTH` | CLKPCE with another bit | changes nothing |
| `CALIBRATE-RATE` | another value in OSCCAL | does not change the 8 MHz |
| `SLEEP-RESERVED` | 4 or 5 in SM2 to SM0 | makes SLEEP do nothing |
| `SLEEP-STANDBY` | standby without a crystal | works all the same |
| `SLEEP-TIMER2` | timer 2 on the clock of the chip in extended standby | runs on |
| `WAKE-SHALLOW` | the start after idle and noise reduction | takes no time |
| `SUPPLY-READS` | BODSE and BODS | read 1 as long as each has an effect |
| `VECTORS-AGAIN` | a second one in IVCE | starts the four cycles again |

## State and scope

The model holds three bytes of fuses, five registers, four short counters for the bits that go away by themselves, the length of a cycle, and the
sleep ([`state.sexp`](state.sexp)).

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 45 rules: 33 the data sheet states, 12 that a board has to answer |
| `contract-obligations.sexp` | the same 45 as promises, each with a positive and a negative check in `crates/semulith-board/src/atmega328p_clock/checks.rs` |
| `expectations/` | 20 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
