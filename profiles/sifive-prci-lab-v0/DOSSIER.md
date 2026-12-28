# DOSSIER — `sifive-prci-lab-v0` (EXPERIMENTAL)

The **clock generator** of SiFive's FE310-G002, which the manual calls PRCI. Opened by `MCU-FE310.2` (`2026-12-28`,
[`docs/tasks/MCU-FE310.md`](../../docs/tasks/MCU-FE310.md)): the first thing that a program for this chip does is to choose its clock.

> **Claim scope.** EXPERIMENTAL. This dossier is the block's contract, and its model is `crates/semulith-board/src/prci.rs`. No board composes it
> yet. The expected reads were derived from the manual by hand, not read off the model.

## The source

One ([`sources.sexp`](sources.sexp)): chapter 6 of the FE310-G002 manual v1p7, read whole.

## The register contract

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `hfrosccfg` | the ring oscillator: divider, trim, on, ready |
| `0x004` | `hfxosccfg` | the crystal oscillator: on, ready |
| `0x008` | `pllcfg` | the PLL: its three ratios, its reference, bypass, whether it drives the core, locked |
| `0x00c` | `plloutdiv` | the divider behind the PLL |
| `0x0f0` | `procmoncfg` | named and not described |

The ring oscillator swings at a frequency that its trim moves, and is divided by 1 to 64. The crystal oscillator gives the 16 MHz of its
crystal. The PLL takes one of the two, divides it, multiplies it and divides it again. A last divider follows. One bit decides whether the
core runs from the ring or from this way.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `ACCESS-OTHER` | an access of another width | refused |
| `RESERVED` | an offset that the map does not name | reads 0, ignores the write, and counts it |
| `RESERVED-BITS` | the reserved bits | read 0 and ignore writes |
| `PROCMON` | what `procmoncfg` does | reads 0 and ignores writes |
| `READY-DELAY` | when an oscillator is ready | at once |
| `HFROSC-CURVE` | the frequency at each trim | the board gives all 32 |
| `HFXOSC-RATE` | the crystal | the board gives its frequency, or says that there is none |
| `PLL-R-BITS` | a `pllr` above 3 | the PLL does not lock |
| `PLL-Q-0` | `pllq` = 0 | the PLL does not lock |
| `PLL-RANGE` | a frequency outside of the ranges | the PLL does not lock and gives no clock |
| `LOCK-DELAY` | when the PLL has locked | at once |
| `OUTDIV-BY1-BITS` | six bits for a field of one | any value but 0 means undivided |
| `STOPPED` | a program that switches its own clock off | the clock stands still, and the board sees it |

## State and scope

The model holds the four registers ([`state.sexp`](state.sexp)). Out of scope are the low-frequency oscillator, whose registers are in the
always-on domain, and the pad `psdclkbypass_n`, which a figure shows and no text describes.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 25 rules: 12 the manual states, 13 that a board has to answer |
| `contract-obligations.sexp` | the same 25 as promises, each with a positive and a negative check in `crates/semulith-board/src/prci/checks.rs` |
| `expectations/` | 12 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
