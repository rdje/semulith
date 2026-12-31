# DOSSIER — `nrf52833-saadc-lab-v0` (EXPERIMENTAL)

The **analog-to-digital converter** (SAADC) of Nordic's nRF52833, the chip of the micro:bit V2. Opened by `MCU-NRF52833.2` (`2026-12-31`,
[`docs/tasks/MCU-NRF52833.md`](../../docs/tasks/MCU-NRF52833.md)): the pins at the edge
of the micro:bit read voltages with it, and so does its microphone. MicroPython sets it up before it runs a program.

## The block

The converter has the 4 KiB from `0x4000_7000` on, and the interrupt 7.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `start` | takes over a buffer |
| `0x004` | `sample` | converts each channel once |
| `0x008` | `stop` | ends everything |
| `0x00c` | `calibrateoffset` | measures the offset |
| `0x100` | `started` | a buffer has been taken over |
| `0x104` | `end` | the buffer is full |
| `0x108` | `done` | a conversion is done |
| `0x10c` | `resultdone` | a result goes to the memory |
| `0x110` | `calibratedone` | the offset has been measured |
| `0x114` | `stopped` | nothing goes on any more |
| `0x118 + 0x8 n` | `limith` of channel n | a result of channel n is not below its high limit |
| `0x11c + 0x8 n` | `limitl` of channel n | one is not above its low limit |
| `0x300` | `inten` | the events that interrupt |
| `0x304` | `intenset` | a 1 lets an event interrupt |
| `0x308` | `intenclr` | a 1 ends that |
| `0x400` | `status` | whether a conversion goes on |
| `0x500` | `enable` | 1 turns the converter on |
| `0x510 + 0x10 n` | `pselp` of channel n | the positive input of channel n |
| `0x514 + 0x10 n` | `pseln` of channel n | its negative input |
| `0x518 + 0x10 n` | `config` of channel n | its settings |
| `0x51c + 0x10 n` | `limit` of channel n | its limits, the low one in the lower half |
| `0x5f0` | `resolution` | the number of bits |
| `0x5f4` | `oversample` | the conversions for one result |
| `0x5f8` | `samplerate` | the timer |
| `0x62c` | `ptr` | the address of the buffer |
| `0x630` | `maxcnt` | its size in results |
| `0x634` | `amount` | the results since START |

The expected reads in `expectations/` were derived from the product specification by hand, before a program ran. The model is `crates/semulith-board/src/nrf52833_saadc.rs`, and the rules that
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
| `SWITCH-TASKS` | a task while the converter is off | nothing |
| `SWITCH-BUSY` | a converter that is turned off while it works | drops the conversion, without an event |
| `START-TIME` | the time from `START` to `STARTED` | none |
| `START-AGAIN` | a further `START` before the buffer is full | drops what goes on, and the new buffer begins |
| `SAMPLE-IDLE` | `SAMPLE` without a buffer that has room | nothing |
| `SAMPLE-BUSY` | `SAMPLE` during a conversion | nothing |
| `CONVERSION-TIME` | the time of a conversion | 2 microseconds after the time in `TACQ` |
| `SETTINGS-WHEN` | the moment at which voltages and settings count | the end of the time in `TACQ`; that time itself counts from its beginning |
| `SETTING-OTHER` | a value that no table names | is like the highest one that is named; an input without a name is one that nothing drives |
| `LADDER-DRIVEN` | a resistor at an input that something drives | changes nothing |
| `LOOSE` | an input that nothing drives, without a resistor | 0 volts |
| `EXACT` | noise and errors | there are none |
| `ROUND` | a fraction in a result | is rounded down |
| `RANGE` | a voltage outside the range | the lowest or the highest result |
| `END-WITHIN` | the channels that are left when the buffer is full | are not converted |
| `EMPTY` | 0 in `MAXCNT` | `END` happens with `STARTED` |
| `AMOUNT-WHEN` | `AMOUNT` before `END` or `STOPPED` | has the number of the last buffer |
| `AVERAGE-ROUND` | a fraction in an average | is rounded down |
| `LIMIT-AVERAGE` | the limits with `OVERSAMPLE` | are compared with the average |
| `STOP-IDLE` | `STOP` while nothing goes on | `STOPPED` happens at once |
| `TIMER-FIRST` | the first sample of the timer | one period after `START` |
| `TIMER-FULL` | the timer after `END`, and with a further `START` | goes on in its beat, and takes nothing until there is a buffer |
| `TIMER-TASK` | `SAMPLE` while the timer is chosen | takes a sample too |
| `TIMER-SHORT` | less than 80 in `CC` | is like 80 |
| `CALIBRATE-TIME` | the time of a calibration | 42 microseconds, as long as the longest conversion |
| `CALIBRATE-BUSY` | a calibration and a conversion that meet | the one that goes on is finished, and the other one does not begin |
| `STATUS-CALIBRATE` | `STATUS` during a calibration | 1 |
| `OUTSIDE` | a buffer outside the data RAM | what goes there is lost, and counted |

## State and scope

The model holds the registers, the conversion that goes on, the average, and the timer ([`state.sexp`](state.sexp)). The chip tells it the
voltages at the pins and at the supplies, and gives it the memory.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 72 rules: 37 the product specification states, 35 that a board has to answer |
| `contract-obligations.sexp` | the same 72 as promises, each with a positive and a negative check in `crates/semulith-board/src/nrf52833_saadc/checks.rs` |
| `expectations/` | 16 steps in 6 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
