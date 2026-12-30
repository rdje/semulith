# DOSSIER — `rp2040-vreg-lab-v0` (EXPERIMENTAL)

The **supply of the core and the reset of the chip** of Raspberry Pi's RP2040. Opened by `MCU-RP2040.2` (`2026-12-30`,
[`docs/tasks/MCU-RP2040.md`](../../docs/tasks/MCU-RP2040.md)): the
block that a program asks why the chip has started. A program that wants a faster clock raises the voltage of the core here.

## The block

Offsets from the block's base, which the chip puts at `0x4006_4000`. Each register is there three times more, at `+ 0x1000`, `+ 0x2000` and
`+ 0x3000`, where a write toggles, sets and clears single bits.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `vreg` | controls and status of the regulator |
| `0x004` | `bod` | controls of the brown-out detection |
| `0x008` | `chip_reset` | where the last reset came from |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/rp2040_vreg.rs`, and the rules that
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
| `ROK-SHUT` | `ROK` when the regulator is shut down | goes low at once |
| `CHANGE-AGAIN` | a second change of the threshold | begins the delay anew |
| `DELAYS` | the delays | have their typical length |
| `THRESHOLDS` | the thresholds | have their nominal value |
| `REASON-BOTH` | of causes that overlap | the supply is told first, then the pin, then the debugger |
| `FLAG-RUN` | a reset by the pin `RUN` | clears `PSM_RESTART_FLAG` |

## State and scope

The model holds three registers, two voltages and the time that has passed ([`state.sexp`](state.sexp)). It is told the voltages and the level of the
pin `RUN`, and says whether the chip is held in reset.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 40 rules: 30 the data sheet states, 10 that a board has to answer |
| `contract-obligations.sexp` | the same 40 as promises, each with a positive and a negative check in `crates/semulith-board/src/rp2040_vreg/checks.rs` |
| `expectations/` | 22 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
