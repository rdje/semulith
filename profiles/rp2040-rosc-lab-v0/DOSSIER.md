# DOSSIER — `rp2040-rosc-lab-v0` (EXPERIMENTAL)

The **ring oscillator** of Raspberry Pi's RP2040. Opened by `MCU-RP2040.2` (`2026-12-30`,
[`docs/tasks/MCU-RP2040.md`](../../docs/tasks/MCU-RP2040.md)): it is
the clock from which the chip runs until a program has started the crystal oscillator.

## The block

Offsets from the block's base, which the chip puts at `0x4006_0000`. Each register is there three times more, at `+ 0x1000`, `+ 0x2000` and
`+ 0x3000`, where a write toggles, sets and clears single bits.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `ctrl` | the switch, and the stages of the ring |
| `0x004` | `freqa` | the drive of the stages 0 to 3 |
| `0x008` | `freqb` | the drive of the stages 4 to 7 |
| `0x00c` | `dormant` | the pause |
| `0x010` | `div` | the divider |
| `0x014` | `phase` | the second output |
| `0x018` | `status` | whether it runs, a bad write, whether it is switched on |
| `0x01c` | `randombit` | a random bit |
| `0x020` | `count` | a counter that goes down with the clock |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/rp2040_rosc.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/rp2040_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `ALIAS-READ` | a read at one of the three other places | an ordinary read |
| `ACCESS-OTHER` | a misaligned access, or one of more than 32 bits | refused |
| `RESERVED` | an offset that the map does not name | reads 0, ignores the write, and counts it |
| `RESERVED-BITS` | the reserved bits | read 0 and ignore writes |
| `CTRL-READ` | what `CTRL` reads after an invalid value | what was written |
| `RANGE-RESET` | a write of `0xAA0`, the range after a reset, to `FREQ_RANGE` | is no bad write |
| `FLAG-PLACE` | a write to `STATUS` at one of the three other places | a 1 in the data clears `BADWRITE` there too |
| `RING-RATE` | how fast the ring is with eight stages and no extra drive | the board's number; 104 MHz give the nominal 6.5 |
| `RANGE-INVALID` | the stages with a range without a name | all eight |
| `DRIVE-CURVE` | the delay of a stage with 0, 1, 2 and 3 bits of drive | 24, 18, 16 and 15 parts: half of it is fixed, the rest goes down with the drive |
| `DIV-READ` | what `DIV` reads | `0xAB0` after a reset, then what was written |
| `START-DELAY` | when the clock is stable after a start | at once |
| `ENABLED-PAUSED` | `ENABLED` during a pause | stays set |
| `WAKE-READ` | `DORMANT` after an interrupt has ended the pause | reads `WAKE` |
| `COUNT-RATE` | what the counter counts | the cycles of the divided clock |
| `COUNT-STOPPED` | the counter without a clock | stands |
| `COUNT-NEW` | a write to a count that is running | the new value counts |
| `RANDOM-SEQUENCE` | the random bits | a fixed sequence, one step for each read, so that a run can be repeated |
| `RANDOM-STOPPED` | the random bit without a clock | stays as it is |

## State and scope

The model holds what a program has written and is told how fast the ring of the chip is ([`state.sexp`](state.sexp)). Its random bits are a sequence
that begins at the same place in each run.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 43 rules: 24 the data sheet states, 19 that a board has to answer |
| `contract-obligations.sexp` | the same 43 as promises, each with a positive and a negative check in `crates/semulith-board/src/rp2040_rosc/checks.rs` |
| `expectations/` | 15 steps in 2 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
