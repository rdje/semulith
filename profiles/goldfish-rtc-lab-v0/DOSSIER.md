# DOSSIER — `goldfish-rtc-lab-v0` (EXPERIMENTAL)

The **clock** that QEMU's RISC-V machine has beside its timer: it knows the date, and it can ring at a given time. Opened by `BOARD-COMPOSE.7` (`2026-12-28`,
[`docs/tasks/BOARD-COMPOSE.md`](../../docs/tasks/BOARD-COMPOSE.md)) for a system by others that wakes itself with it.

The block was made up for the Android emulator, and no chip has it. So its source is not a manual but QEMU's code,
at the commit that also places it in the machine ([`sources.sexp`](sources.sexp)). The rules state in their own words what that code does. They name
the function that shows it, and nothing of the code is copied. Where the older description and the code differ, the code counts.

## The registers

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `time_low` | the low half of the time; a read keeps the high half |
| `0x004` | `time_high` | the high half that the last read of `TIME_LOW` kept |
| `0x008` | `alarm_low` | the low half of the alarm time; a write sets the alarm |
| `0x00c` | `alarm_high` | the high half of the alarm time |
| `0x010` | `irq_enabled` | bit 0: a request raises the line |
| `0x014` | `clear_alarm` | a write stops the alarm |
| `0x018` | `alarm_status` | 1 while an alarm waits |
| `0x01c` | `clear_interrupt` | a write ends the request |

Two orders matter. The low half of the time is read first, because that read keeps the high half. The high half of an alarm is written first, because
the write of the low one sets it.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the clock has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `WIDTH-OTHER` | an access of another width, or a misaligned one | refused |
| `GRAIN` | how finely the time moves | the board says how many nanoseconds have passed, and the time moves on by them |
| `START` | the date at which the machine is switched on | the board states it, so two runs of a program see the same times |
| `READ-HIGH-FIRST` | `TIME_HIGH` before the first read of `TIME_LOW` | reads 0 |
| `ALARM-FAR` | an alarm centuries ahead | waits, like any other |
| `RING-DELAY` | when an alarm rings | at the moment at which the time reaches it, or when the board next lets time pass |

## State and scope

The model holds the time, the alarm and a kept half of the time ([`state.sexp`](state.sexp)). It never asks the computer on which it runs for the date.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 29 rules: 23 QEMU's code states, 6 that a board has to answer |
| `contract-obligations.sexp` | the same 29 as promises, each with a positive and a negative check in `crates/semulith-board/src/goldfish/checks.rs` |
| `expectations/` | 20 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
