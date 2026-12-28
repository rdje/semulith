# DOSSIER — `sifive-otp-lab-v0` (EXPERIMENTAL)

A **memory that is programmed once** (OTP) of SiFive's FE310-G002: 8 KiB whose bits can be turned from 0 to 1, and never back.
Opened by `MCU-FE310.2` (`2026-12-28`, [`docs/tasks/MCU-FE310.md`](../../docs/tasks/MCU-FE310.md)). The chip can start its first program from
here.

> **Claim scope.** EXPERIMENTAL. This dossier is the block's contract, and its model is `crates/semulith-board/src/otp.rs`. No board composes it
> yet. The expected reads were derived from the manual by hand, not read off the model.

## The source

One ([`sources.sexp`](sources.sexp)): chapter 12 of the FE310-G002 manual v1p7, read whole, with section 5.1.2. For the memory itself the
chapter refers to a data sheet that it does not name. So more than half of the rules here are open points.

## The register contract

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `otp_lock` | the lock between reads of the window and a program |
| `0x004` | `otp_ck` | the clock of the memory |
| `0x008` | `otp_oe` | its output enable |
| `0x00c` | `otp_sel` | its chip select |
| `0x010` | `otp_we` | its write enable |
| `0x014` | `otp_mr` | its mode |
| `0x018` | `otp_mrr` | the voltage for reading |
| `0x01c` | `otp_mpp` | the voltage for writing |
| `0x020` | `otp_vrren` | enables the voltage for reading |
| `0x024` | `otp_vppen` | enables the voltage for writing |
| `0x028` | `otp_a` | the address |
| `0x02c` | `otp_d` | the data that go in |
| `0x030` | `otp_q` | the data that come out |
| `0x034` | `otp_rsctrl` | the times of a read |

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right. For the programming it is strict: a pulse that is not as the
procedure has it programs nothing, so that a program with a mistake is noticed here and not on a chip.

| Record | What is open | What the model does |
| --- | --- | --- |
| `ACCESS-OTHER` | an access of another width | refused |
| `RESERVED` | an offset without a register | reads 0, ignores the write, and counts it |
| `RESERVED-BITS` | the reserved bits | read 0 and ignore writes |
| `FIELDS` | the width of most registers | 32 bits; the lock has bit 0 only, and the clock is bit 0 |
| `RESET-KEPT` | the registers after a reset | 0 |
| `WINDOW-WIDTH` | the widths of a read of the window | 8, 16 and 32 bits; wider ones are refused |
| `UNLOCKED` | a write without the lock | it is taken, and no bit is programmed |
| `WORD` | the size of a word, and what `otp_a` counts | 32 bits, and `otp_a` is the number of the word |
| `Q` | when `otp_q` has which word | always the one that `otp_a` names |
| `Q-WRITE` | a write to `otp_q` | ignored, and counted |
| `SIGNALS` | five signals of the memory | they are kept and do nothing |
| `ONE-BIT` | a pulse with several bits, or none | programs nothing |
| `PULSE-SHORT` | a pulse of less than 50 us | programs nothing |
| `VOLTAGES` | a pulse with other voltages, or too early | programs nothing |
| `UNSTEADY` | a pulse during which a register changes | programs nothing |
| `CLOCK-RANGE` | a clock outside 1 MHz to 37 MHz | reads are right, and a pulse programs nothing |
| `MARGIN` | a bit that fails with a margin | there is none |

## State and scope

The model holds the memory, the registers and three times ([`state.sexp`](state.sexp)).

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 28 rules: 11 the manual states, 17 that a board has to answer |
| `contract-obligations.sexp` | the same 28 as promises, each with a positive and a negative check in `crates/semulith-board/src/otp/checks.rs` |
| `expectations/` | 14 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
