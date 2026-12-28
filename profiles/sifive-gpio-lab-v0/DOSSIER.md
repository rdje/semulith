# DOSSIER — `sifive-gpio-lab-v0` (EXPERIMENTAL)

The **pins** of SiFive's FE310-G002, 32 of them behind one block of registers. Opened by `MCU-FE310.2` (`2026-12-28`,
[`docs/tasks/MCU-FE310.md`](../../docs/tasks/MCU-FE310.md)): everything that the chip does to the world outside goes through them.

> **Claim scope.** EXPERIMENTAL. This dossier is the block's contract, and its model is `crates/semulith-board/src/gpio.rs`. No board composes it
> yet. The expected reads were derived from the manual by hand, not read off the model.

## The source

One ([`sources.sexp`](sources.sexp)): chapter 17 of the FE310-G002 manual v1p7, read whole. Its Figure 9 has the circuit of a pin, and
several rules are in the figure alone: where the edges are taken, that a pending bit does not need its enable, and that a level sets its bit
again.

## The register contract

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `input_val` | the values of the pins that are let in |
| `0x004` | `input_en` | which pins are let in |
| `0x008` | `output_en` | which pins the chip drives |
| `0x00c` | `output_val` | to which level |
| `0x010` | `pue` | which pins are pulled up |
| `0x014` | `ds` | the drive strengths |
| `0x018` | `rise_ie` | a rise interrupts |
| `0x01c` | `rise_ip` | there was a rise |
| `0x020` | `fall_ie` | a fall interrupts |
| `0x024` | `fall_ip` | there was a fall |
| `0x028` | `high_ie` | a high level interrupts |
| `0x02c` | `high_ip` | there was a high level |
| `0x030` | `low_ie` | a low level interrupts |
| `0x034` | `low_ip` | there was a low level |
| `0x038` | `iof_en` | which pins belong to a device of the chip |
| `0x03c` | `iof_sel` | to which of two |
| `0x040` | `out_xor` | which outputs are inverted |

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `ACCESS-OTHER` | an access of another width | refused |
| `RESERVED` | an offset that the map does not name | reads 0, ignores the write, and counts it |
| `INPUT-VAL-WRITE` | a write to `input_val` | ignored, and counted |
| `FLOATING` | a pin that nothing drives | its level is 0 |
| `CONFLICT` | a pin that is driven from both sides | the chip's level counts, and the board can ask which pins these are |
| `IOF-SIGNALS` | which signals of a pin a function controls | the chip that composes the block says it for each function |
| `SYNC` | how long a pulse has to be | every level is seen at once |

## State and scope

The model holds the registers and the value of each pin ([`state.sexp`](state.sexp)). Out of scope are currents, and the logic that wakes the
chip, which the figure names as not shown.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 25 rules: 18 the manual states, 7 that a board has to answer |
| `contract-obligations.sexp` | the same 25 as promises, each with a positive and a negative check in `crates/semulith-board/src/gpio/checks.rs` |
| `expectations/` | 18 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
