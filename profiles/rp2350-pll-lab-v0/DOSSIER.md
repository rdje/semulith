# DOSSIER — `rp2350-pll-lab-v0` (EXPERIMENTAL)

A **PLL** of Raspberry Pi's RP2350, which has two of them. Opened by `MCU-RP2350.2` (`2026-12-31`,
[`docs/tasks/MCU-RP2350.md`](../../docs/tasks/MCU-RP2350.md)): a
program for this chip gets its 150 MHz from one of them and the 48 MHz for USB from the other.

## The block

Offsets from the block's base, which the chip puts at `0x4005_0000` for the system and at `0x4005_8000` for USB. Each register is there three times more, at `+ 0x1000`, `+ 0x2000` and
`+ 0x3000`, where a write toggles, sets and clears single bits.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `cs` | the lock, a lost lock, the bypass, and the divider of the reference |
| `0x004` | `pwr` | which parts are powered down |
| `0x008` | `fbdiv_int` | the factor |
| `0x00c` | `prim` | the two last dividers |
| `0x010` | `intr` | the flag of a lost lock |
| `0x014` | `inte` | whether the flag interrupts |
| `0x018` | `intf` | an interrupt without the flag |
| `0x01c` | `ints` | the interrupt itself |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/rp2350_pll.rs`, and the rules that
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
| `LOCK-DELAY` | when a PLL has locked | at once |
| `RANGE` | settings outside of the limits | it never locks and gives no clock |
| `REFDIV-0` | a `REFDIV` of 0 | as with other settings outside of the limits |
| `POSTDIV-0` | a last divider of 0 | no clock |
| `BYPASS-OFF` | the bypass of a PLL that is powered down | no clock |
| `NO-REFERENCE` | no reference | no lock and no clock |
| `LOSS-LEVEL` | the flag of a lost lock while there is no lock | only the moment of the loss sets it |
| `LOSS-WANTED` | a PLL that a program powers down | loses its lock, and the flag is set |
| `LOSS-ONE-FLAG` | the flags in `CS` and `INTR` | are one |
| `FLAG-PLACE` | a write to `CS` or `INTR` at one of the three other places | a 1 in the data clears the flag of a lost lock there too |

## State and scope

The model holds what a program has written and whether a lock was lost ([`state.sexp`](state.sexp)), and is told how fast its reference is. Lock and
output follow from both.

## Beside the RP2040

The four registers of `rp2040-pll-lab-v0` are here with the same bits, at another base. Bit 30 of `CS` and the four registers behind them are new:
they note a lost lock and make an interrupt of it.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 30 rules: 16 the data sheet states, 14 that a board has to answer |
| `contract-obligations.sexp` | the same 30 as promises, each with a positive and a negative check in `crates/semulith-board/src/rp2350_pll/checks.rs` |
| `expectations/` | 23 steps in 2 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
