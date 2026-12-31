# DOSSIER — `rp2350-psm-lab-v0` (EXPERIMENTAL)

The **power-on state machine** of Raspberry Pi's RP2350. Opened by `MCU-RP2350.2` (`2026-12-31`,
[`docs/tasks/MCU-RP2350.md`](../../docs/tasks/MCU-RP2350.md)): the
sequence that wakes the chip. A program meets it when it resets the other processor, and when it says what the watchdog restarts.

## The block

Offsets from the block's base, which the chip puts at `0x4001_8000`. Each register is there three times more, at `+ 0x1000`, `+ 0x2000` and
`+ 0x3000`, where a write toggles, sets and clears single bits.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `frce_on` | holds what is written, and does nothing |
| `0x004` | `frce_off` | parts that are held in reset |
| `0x008` | `wdsel` | parts that the watchdog resets |
| `0x00c` | `done` | parts that are ready |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/rp2350_psm.rs`, and the rules that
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
| `STEP-TIME` | a step of the sequence | takes a cycle |
| `TOGETHER` | the ten memories | are one step, and do not wait for each other |
| `STOPPED` | a ring oscillator that stops later | is still done |
| `FORCE-STAYS` | a part that is forced into reset | stays there until its bit is cleared |
| `WATCHDOG-KEEPS` | the registers when the watchdog fires | keep what they hold |

## State and scope

The model holds one bit for each part and three registers ([`state.sexp`](state.sexp)). It is told when the ring oscillator is stable and when the
watchdog fires, and says which parts are out of reset.

**Against the RP2040.** There are 25 parts instead of 17, and every bit has another meaning. The reset controller comes before the clock generators.
`FRCE_ON` does nothing. The maker's library still selects all parts but the two oscillators for the watchdog, and its comment says that these go on; but
the first part of the sequence is new and is selected, so by the word of the data sheet both start again too.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 26 rules: 17 the data sheet states, 9 that a board has to answer |
| `contract-obligations.sexp` | the same 26 as promises, each with a positive and a negative check in `crates/semulith-board/src/rp2350_psm/checks.rs` |
| `expectations/` | 19 steps in 2 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
