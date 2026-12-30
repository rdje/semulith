# DOSSIER — `rp2040-pll-lab-v0` (EXPERIMENTAL)

A **PLL** of Raspberry Pi's RP2040, which has two of them. Opened by `MCU-RP2040.2` (`2026-12-30`,
[`docs/tasks/MCU-RP2040.md`](../../docs/tasks/MCU-RP2040.md)): a
program for this chip gets its 125 MHz from one of them and the 48 MHz for USB from the other.

## The block

Offsets from the block's base, which the chip puts at `0x4002_8000` for the system and at `0x4002_C000` for USB. Each register is there three times more, at `+ 0x1000`, `+ 0x2000` and
`+ 0x3000`, where a write toggles, sets and clears single bits.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `cs` | the lock, the bypass, and the divider of the reference |
| `0x004` | `pwr` | which parts are powered down |
| `0x008` | `fbdiv_int` | the factor |
| `0x00c` | `prim` | the two last dividers |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/rp2040_pll.rs`, and the rules that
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
| `LOCK-DELAY` | when a PLL has locked | at once |
| `RANGE` | settings outside of the limits | it never locks and gives no clock |
| `REFDIV-0` | a `REFDIV` of 0 | as with other settings outside of the limits |
| `POSTDIV-0` | a last divider of 0 | no clock |
| `BYPASS-OFF` | the bypass of a PLL that is powered down | no clock |
| `NO-REFERENCE` | no reference | no lock and no clock |

## State and scope

The model holds the four registers ([`state.sexp`](state.sexp)) and is told how fast its reference is. Lock and output follow from both.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 23 rules: 13 the data sheet states, 10 that a board has to answer |
| `contract-obligations.sexp` | the same 23 as promises, each with a positive and a negative check in `crates/semulith-board/src/rp2040_pll/checks.rs` |
| `expectations/` | 11 steps in 1 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
