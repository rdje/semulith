# DOSSIER — `rp2350-rosc-lab-v0` (EXPERIMENTAL)

The **ring oscillator** of Raspberry Pi's RP2350. Opened by `MCU-RP2350.2` (`2026-12-31`,
[`docs/tasks/MCU-RP2350.md`](../../docs/tasks/MCU-RP2350.md)): it is
the clock from which the chip runs until a program has started the crystal oscillator.

## The block

Offsets from the block's base, which the chip puts at `0x400E_8000`. Each register is there three times more, at `+ 0x1000`, `+ 0x2000` and
`+ 0x3000`, where a write toggles, sets and clears single bits.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `ctrl` | the switch, and the stages of the ring |
| `0x004` | `freqa` | the drive of the stages 0 to 3 |
| `0x008` | `freqb` | the drive of the stages 4 to 7 |
| `0x00c` | `random` | a beginning for the random drives |
| `0x010` | `dormant` | the pause |
| `0x014` | `div` | the divider |
| `0x018` | `phase` | the second output |
| `0x01c` | `status` | whether it runs, a bad write, whether it is switched on |
| `0x020` | `randombit` | a random bit |
| `0x024` | `count` | a counter that goes down with the clock |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/rp2350_rosc.rs`, and the rules that
all devices of the RP2040 and the RP2350 share are in `crates/semulith-board/src/rp2040_bus.rs`.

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
| `RING-RATE` | how fast the ring is with eight stages and no extra drive | the board's number; 88 MHz give the nominal 11 |
| `RANGE-INVALID` | the stages with a range without a name | all eight |
| `DRIVE-CURVE` | the delay of a stage with 0, 1, 2 and 3 bits of drive | 96, 48, 32 and 24 parts: the double drive has half the delay, and so on |
| `RANDOM-DRIVE` | the delay of a stage with a random drive | 45 parts, the mean of its eight settings, at any time |
| `RANDOM-WORD` | the two bits for the random drives without `0x9696` | count |
| `SEED` | `RANDOM` | reads what was written, and changes nothing else |
| `DIV-START` | the divider after a reset | 8, and `DIV` reads `0xAA08` |
| `DIV-READ` | what `DIV` reads after an invalid value | what was written |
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

**Against the RP2040.** The drive of the first two stages can change at random, and does so after a reset. The shorter ranges keep the first stages of
the ring and not the last ones, the divider has seven bits and another password, the counter has sixteen bits, and from the fourth register on every
offset has moved by four.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 48 rules: 25 the data sheet states, 23 that a board has to answer |
| `contract-obligations.sexp` | the same 48 as promises, each with a positive and a negative check in `crates/semulith-board/src/rp2350_rosc/checks.rs` |
| `expectations/` | 16 steps in 2 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
