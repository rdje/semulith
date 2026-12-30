# DOSSIER — `nrf52833-power-lab-v0` (EXPERIMENTAL)

The **power control** (POWER) of Nordic's nRF52833, the chip of the micro:bit V2. Opened by `MCU-NRF52833.2` (`2026-12-30`,
[`docs/tasks/MCU-NRF52833.md`](../../docs/tasks/MCU-NRF52833.md)): a program asks it why the
chip was reset, and the supply of the USB socket shows there.

## The block

The power control stands at `0x4000_0000`. It shares its 4 KiB of addresses, its interrupt and the two registers INTENSET and INTENCLR
with the clock control, and each of the two has its own bits there.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x078` | `constlat` | the mode of constant latency |
| `0x07c` | `lowpwr` | the mode of low power |
| `0x108` | `pofwarn` | the supply is low |
| `0x114` | `sleepenter` | the processor went to sleep |
| `0x118` | `sleepexit` | it woke up |
| `0x11c` | `usbdetected` | the USB supply came |
| `0x120` | `usbremoved` | it went |
| `0x124` | `usbpwrrdy` | its regulator is ready |
| `0x304` | `intenset` | a 1 lets an event interrupt |
| `0x308` | `intenclr` | a 1 ends that |
| `0x400` | `resetreas` | why the chip was reset |
| `0x428` | `ramstatus` | the memory, for old programs |
| `0x438` | `usbregstatus` | the USB supply |
| `0x500` | `systemoff` | a 1 turns the chip off |
| `0x510` | `pofcon` | the early warning and its thresholds |
| `0x51c` | `gpregret` | a byte that outlives a reset |
| `0x520` | `gpregret2` | a second one |
| `0x578` | `dcdcen` | the converter is used |
| `0x640` | `mainregstatus` | where the supply is connected |
| `0x900 + 0x10 n` | `power` of part n | the sections of a part, and what they keep |
| `0x904 + 0x10 n` | `powerset` of part n | a 1 sets a bit |
| `0x908 + 0x10 n` | `powerclr` of part n | a 1 clears a bit |

The expected reads in `expectations/` were derived from the product specification by hand, before a program ran. The model is `crates/semulith-board/src/nrf52833_power.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/nrf52_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `TASK-OTHER` | a write of another value than 1 to a task | starts nothing |
| `TASK-READ` | a read of a task | 0 |
| `EVENT-OTHER` | a write of another value than 0 to an event | is ignored |
| `INTERRUPT-END` | the end of a request | with the store that clears its event or disables it |
| `ACCESS-OTHER` | a misaligned access, or not one of 32 bits | refused |
| `RESERVED` | an offset that the overview does not name | reads 0, ignores the write, and counts it |
| `RESERVED-BITS` | the reserved bits | read 0 and ignore writes |
| `WARNS-AGAIN` | a supply that stays low | one warning |
| `THRESHOLD-LOW` | the values 0 to 3 of `THRESHOLD` | 1.3 V to 1.6 V |
| `LEVELS` | the levels of one chip | the nominal thresholds, 50 mV of hysteresis, 1.6 V for the brownout |
| `WATCHES-AGAIN` | a comparator that becomes active again | warns like one that is enabled |
| `USB-RESET` | a USB supply that is there after a reset | no event |
| `USB-TIME` | the time of the USB regulator | always the typical one, 1 ms |
| `USB-OFF` | the regulator without its supply or its device | not ready |
| `OFF-OTHER` | another value for `SYSTEMOFF` | nothing |
| `OFF-READ` | a read of `SYSTEMOFF` | 0 |
| `RAM-MISSING` | the bits of sections that are not there | are kept, and do nothing |
| `RAM-TIME` | the time until a section is on | none |
| `RAMSTATUS-RESET` | `RAMSTATUS` after a reset | 0xf, as the sections are |

## State and scope

The model holds the settings, the reasons of the resets, and what the board and the chip have told it: the two voltages, the USB
supply, whether the processor sleeps, and whether the fast clock runs ([`state.sexp`](state.sexp)). It says when the chip has to be reset. What a
reset spares is a table of the product specification, and other parts of the chip ask it here.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 54 rules: 35 the product specification states, 19 that a board has to answer |
| `contract-obligations.sexp` | the same 54 as promises, each with a positive and a negative check in `crates/semulith-board/src/nrf52833_power/checks.rs` |
| `expectations/` | 19 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
