# DOSSIER — `nrf52833-pwm-lab-v0` (EXPERIMENTAL)

A **pulse unit** (PWM) of Nordic's nRF52833, the chip of the micro:bit V2, which has four. Opened by `MCU-NRF52833.2` (`2026-12-31`,
[`docs/tasks/MCU-NRF52833.md`](../../docs/tasks/MCU-NRF52833.md)): the loudspeaker
of the micro:bit plays sounds with one, and strips of lights, servos and dimmed lights get their signals from it.

## The block

The units have 4 KiB each, from `0x4001_C000`, `0x4002_1000`, `0x4002_2000` and `0x4002_D000` on, and the interrupts 28, 33, 34 and 45.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x004` | `stop` | ends the pulses with the period |
| `0x008` to `0x00c` | `seqstart0…1` | plays sequence n |
| `0x010` | `nextstep` | goes on to the next values |
| `0x104` | `stopped` | there are no pulses any more |
| `0x108` to `0x10c` | `seqstarted0…1` | sequence n begins |
| `0x110` to `0x114` | `seqend0…1` | its last values count |
| `0x118` | `pwmperiodend` | a period is over |
| `0x11c` | `loopsdone` | the last sequence of a loop has its last values |
| `0x200` | `shorts` | events that start tasks of the unit |
| `0x300` | `inten` | the events that interrupt |
| `0x304` | `intenset` | a 1 lets an event interrupt |
| `0x308` | `intenclr` | a 1 ends that |
| `0x500` | `enable` | 1 turns the unit on |
| `0x504` | `mode` | 1 lets the counter go down too |
| `0x508` | `countertop` | the top of the counter |
| `0x50c` | `prescaler` | the step of the counter |
| `0x510` | `decoder` | how values are spread, and when the next ones count |
| `0x514` | `loop` | how often the sequences are played |
| `0x520 + 0x20 n` | `ptr` of sequence n | the address of sequence n |
| `0x524 + 0x20 n` | `cnt` of sequence n | its number of values |
| `0x528 + 0x20 n` | `refresh` of sequence n | further periods for each value |
| `0x52c + 0x20 n` | `enddelay` of sequence n | further periods for the last one |
| `0x560` to `0x56c` | `psel0…3` | the pin of channel n |

The expected reads in `expectations/` were derived from the product specification by hand, before a program ran. The model is `crates/semulith-board/src/nrf52833_pwm.rs`, and the rules that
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
| `RESERVED-BITS` | the reserved bits | read 0 and ignore writes; those of the registers for pins keep what is written |
| `SWITCH-TASKS` | a task while the unit is off | nothing |
| `SWITCH-BUSY` | a unit that is turned off while there are pulses | lets its pins go at once, without an event |
| `CLOCK-CHANGE` | another `MODE` or `PRESCALER` within a period | counts at once, and the period keeps its place |
| `TOP-SMALL` | less than 3 for the top of the counter | is like 3 |
| `START-TIME` | the time from `SEQSTART` to the first period | none: it begins with the next cycle |
| `START-BUSY` | `SEQSTART` while there are pulses | the sequence begins with the next period, and the one before is over |
| `WAVE-FOURTH` | the fourth channel in the mode in which the memory has the top | keeps its last value |
| `DECODER-CHANGE` | another value in `DECODER` | counts from the next values on that are read |
| `COUNT-REST` | values that do not fill a group | are not played; a sequence without a whole group lasts as long as one with a single group, and the pulses stay as they are |
| `FIRST-VALUE` | the pulses before any value is read | there are none: the pins are low |
| `FETCH-WHEN` | the time at which a value is read | when the period begins in which it counts; the memory is always fast enough |
| `CHAIN-WHEN` | `PTR` and `CNT` of a sequence that follows another one | are read when it begins |
| `STEP-TWICE` | several `NEXTSTEP` in a period | are like one |
| `STOP-IDLE` | `STOP` without pulses | `STOPPED` happens at once |
| `STOP-START` | `STOP` and `SEQSTART` in the same period | a `STOP` takes back a start before it; a start after it begins anew when the period is over |
| `OUTSIDE` | a value from a place without data RAM | is 0, and counted |

## State and scope

The model holds the registers, the counter, the values in use, and the sequence that plays ([`state.sexp`](state.sexp)). The chip gives it the
memory and takes the levels of its pins.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 64 rules: 41 the product specification states, 23 that a board has to answer |
| `contract-obligations.sexp` | the same 64 as promises, each with a positive and a negative check in `crates/semulith-board/src/nrf52833_pwm/checks.rs` |
| `expectations/` | 30 steps in 4 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
