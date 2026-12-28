# DOSSIER — `sifive-clint-lab-v0` (EXPERIMENTAL)

The fourth device unit: SiFive's **core-local interruptor** (CLINT), which gives each hart its timer interrupt and its software
interrupt. [archogen](../../docs/ARCHOGEN_INTEGRATION.md)'s first machine has one at `0x0200_0000`, where the FU540-C000 has its
own. Opened by `P5-BOARD.15` (`2026-12-24`, [`docs/tasks/P5-BOARD.md`](../../docs/tasks/P5-BOARD.md)).

> **Claim scope.** EXPERIMENTAL. This dossier is the block's contract, and its model is `crates/semulith-board/src/clint.rs`.
> [`virtboard-lab-v0`](../virtboard-lab-v0/DOSSIER.md) composes it. The expected reads were derived from the manual before the model
> existed.

## The sources

Two ([`sources.sexp`](sources.sexp)). Chapter 9 of the FU540-C000 manual gives the registers and what a reset does. The RISC-V
machine-level ISA, §2.1.2.1, gives the rules of `mtime` and `mtimecmp` that the manual leaves out: the comparison is unsigned, the
count wraps around, and a 32-bit write changes one half.

The manual's Table 37 has a misprint. The reserved row after `msip` repeats the addresses of the later gap, `0x2004028` to
`0x200bff7`. The gap it stands for is `0x2000014` to `0x2003fff`, and it is treated as reserved (`RESERVED`).

## The register contract

| Offset | Register | Width |
| --- | --- | --- |
| `0x0000 + 4n` | `msip` of hart n: bit 0 is its software interrupt | 32 bits |
| `0x4000 + 8n` | `mtimecmp` of hart n | 64 bits |
| `0xBFF8` | `mtime`, one for all harts | 64 bits |

The timer interrupt of a hart is a level, not an event: it is pending while `mtime` is greater than or equal to its `mtimecmp`. So a
handler ends it by writing a later time. The 18 rules are in [`requirements.sexp`](requirements.sexp), and
[`contract-obligations.sexp`](contract-obligations.sexp) makes each a promise to a board (contract `sifive-clint-v0`, version 0).

## What the sources leave open

Six records carry the mark `composition_disposition "required"`: the board that composes the block has to answer each with
exactly one decision. `virtboard-lab-v0` has. The model alone makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `HARTS` | how many harts a machine has | as many as the board says |
| `MTIME-TICK` | how long a tick is | the board says when one has passed |
| `MTIMECMP-RESET` | what `mtimecmp` holds after power-on | 0: a program that enables the interrupt before it sets a time is interrupted at once, and its mistake shows |
| `MTIP-DELAY` | how soon MTIP follows the comparison | at once |
| `ACCESS-OTHER` | an access of a width the text does not name | 32 bits at `mtime` reach one half; the others are refused. An atomic operation, which the manual allows (Table 6), is the board's to answer |
| `RESERVED` | an access to a reserved offset | reads 0, ignores the write, and counts it |

## State and scope

The model's state is one counter and two values for each hart ([`state.sexp`](state.sexp)). Out of scope are the clock that
drives `mtime`, and the delegation of its interrupts to supervisor mode, which is the processor's.

## Status

Its book is [`docs/models/sifive-clint-lab-v0/`](../../docs/models/sifive-clint-lab-v0/src/introduction.md).

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 18 rules: 12 the sources state, 6 that a board has to answer |
| `contract-obligations.sexp` | the same 18 as promises, each with a positive and a negative check in `crates/semulith-board/src/clint/checks.rs` |
| `expectations/` | 14 steps in three files: the timer, the software interrupt, a compare value written in halves |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pins, the state, the decisions, the release identity |
| `registers.sexp` | where each register is, how wide it is and how it is accessed; a test compares it with the model |
