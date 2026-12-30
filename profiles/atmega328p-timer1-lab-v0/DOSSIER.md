# DOSSIER — `atmega328p-timer1-lab-v0` (EXPERIMENTAL)

**Timer 1** of Microchip's ATmega328P, the microcontroller of the Arduino UNO. Opened by `MCU-AVR.2` (`2026-12-30`,
[`docs/tasks/MCU-AVR.md`](../../docs/tasks/MCU-AVR.md)): a counter
of sixteen bits that measures time and signals, interrupts the program, and makes pulses at two pins.

## The block

Addresses among the data. IN and OUT reach only `TIFR1`, at `0x20` less. The upper byte of a register of sixteen bits follows the lower one.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x036` | `tifr1` | the flags: the overflow, the two matches, and the capture |
| `0x06f` | `timsk1` | the interrupts that are enabled |
| `0x080` | `tccr1a` | what the outputs do, and a part of the mode |
| `0x081` | `tccr1b` | the capture, the rest of the mode, and the clock |
| `0x082` | `tccr1c` | forced matches |
| `0x084` | `tcnt1l` | the counter |
| `0x085` | `tcnt1h` | its upper byte, by way of the shared one |
| `0x086` | `icr1l` | the captured count, or TOP |
| `0x087` | `icr1h` | its upper byte, by way of the shared one |
| `0x088` | `ocr1al` | a value to compare with, or TOP |
| `0x089` | `ocr1ah` | its upper byte |
| `0x08a` | `ocr1bl` | a second value |
| `0x08b` | `ocr1bh` | its upper byte |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/atmega328p_timer1.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/atmega328p_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `RESERVED-MODE` | mode 13 | is mode 12 |
| `BLOCK-ROUND` | a blocked match at TOP in the modes 4 and 12 | does not end the round |
| `ZERO-WRITTEN` | 0 written to the counter on its way down | the counter goes up from there |
| `SWITCH` | a compare value that waits when the mode is left | takes effect |
| `SYMMETRY` | the level after TOP, when the compare value was TOP until then | is that after a match on the way up |
| `ABOVE-TOP` | a counter above TOP, or a compare value | the counter goes on its way, up to 65535 and to 0 or down to TOP, and the pulse does not end |
| `TOP-ZERO` | two slopes with TOP at 0 | the counter stays at 0, and the outputs are as at TOP |
| `CAPTURE-COUNT` | the captured count when the counter moves in the same moment | is the one before it |
| `EDGE-CHANGE` | a change of `ICES1` or `ICNC1` | captures nothing while the input stands still |
| `SET-AND-CLEAR` | a flag that is cleared while an event sets it | is set |

## State and scope

The model holds four registers of sixteen bits, two compare values in effect, the byte that the registers share, the direction of the
counter, both outputs, whether the next match is blocked, and the last samples of the input ([`state.sexp`](state.sexp)). The counter itself is in `crates/semulith-board/src/atmega328p_timer.rs`, for all three timers of the chip.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 52 rules: 42 the data sheet states, 10 that a board has to answer |
| `contract-obligations.sexp` | the same 52 as promises, each with a positive and a negative check in `crates/semulith-board/src/atmega328p_timer1/checks.rs` |
| `expectations/` | 23 steps in 4 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
