# DOSSIER — `nrf52833-gpio-lab-v0` (EXPERIMENTAL)

A **port of pins** (GPIO) of Nordic's nRF52833, the chip of the micro:bit V2. Opened by `MCU-NRF52833.2` (`2026-12-30`,
[`docs/tasks/MCU-NRF52833.md`](../../docs/tasks/MCU-NRF52833.md)): the lights,
the buttons and every line to another chip go through them.

## The block

There are two: P0 at `0x5000_0000` with 32 pins, and P1 at `0x5000_0300` with ten.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x504` | `out` | the levels of the outputs |
| `0x508` | `outset` | a 1 raises a pin |
| `0x50c` | `outclr` | a 1 lowers one |
| `0x510` | `in` | the levels of the pins |
| `0x514` | `dir` | the pins that are outputs |
| `0x518` | `dirset` | a 1 makes a pin an output |
| `0x51c` | `dirclr` | a 1 makes it an input |
| `0x520` | `latch` | the pins that have seen their level |
| `0x524` | `detectmode` | where DETECT comes from |
| `0x700` to `0x77c` | `pin_cnf0…31` | how a pin drives, pulls and waits |

The expected reads in `expectations/` were derived from the product specification by hand, before a program ran. The model is `crates/semulith-board/src/nrf52833_gpio.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/nrf52_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `ACCESS-OTHER` | a misaligned access, or not one of 32 bits | refused |
| `RESERVED` | an offset that the overview does not name | reads 0, ignores the write, and counts it |
| `RESERVED-BITS` | the reserved bits | read 0 and ignore writes |
| `PINS-ABSENT` | the pins 10 to 31 of P1 | have no bits, and their PIN_CNF reads 0 |
| `IN-DISCONNECTED` | IN of a pin whose input buffer is disconnected | 0 |
| `VALUES-OTHER` | the value 2 of `PULL` and the value 1 of `SENSE` | no pull, and no wait |
| `LATCH-ZERO` | a write of 0 to `LATCH` | does nothing at all |

## State and scope

The model holds the registers, the levels of the wires behind the pins, and what other devices have decided for a pin
([`state.sexp`](state.sexp)). It says for each pin whether it drives its wire, pulls it, or leaves it alone.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 25 rules: 18 the product specification states, 7 that a board has to answer |
| `contract-obligations.sexp` | the same 25 as promises, each with a positive and a negative check in `crates/semulith-board/src/nrf52833_gpio/checks.rs` |
| `expectations/` | 8 steps in 1 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
