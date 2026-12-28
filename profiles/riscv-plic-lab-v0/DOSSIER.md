# DOSSIER — `riscv-plic-lab-v0` (EXPERIMENTAL)

RISC-V's **platform-level interrupt controller** (PLIC), which brings the interrupts of a machine's devices to its harts. Opened by
`P7-COMPUTER.2` (`2026-12-24`, [`docs/tasks/P7-COMPUTER.md`](../../docs/tasks/P7-COMPUTER.md)): a disk that has to be asked whether it
is done is of little use.

> **Claim scope.** EXPERIMENTAL. This dossier is the block's contract, and its model is `crates/semulith-board/src/plic.rs`.
> [`computer-lab-v0`](../computer-lab-v0/DOSSIER.md) composes it. The expected reads were derived from the specification before the model
> existed.

## The source

One ([`sources.sexp`](sources.sexp)): the RISC-V PLIC specification 1.0.0, ratified in March 2023, 18 pages, read whole. It fixes the
registers and what a claim and a completion do. How large a block is, it leaves to the platform.

## The register contract

| Offset | Register |
| --- | --- |
| `0x000000 + 4n` | the priority of source n |
| `0x001000 + 4m` | the pending bits of sources 32m to 32m + 31 |
| `0x002000 + 0x80c + 4m` | the enable bits of the same sources for context c |
| `0x200000 + 0x1000c` | the threshold of context c |
| `0x200004 + 0x1000c` | claim (a load) and complete (a store) of context c |

Every register is 32 bits wide. A context is a hart in one privilege mode.

An interrupt goes round like this. The line of a device goes on, and the gateway of its source makes one request of it: the pending bit is
set. Every context for which the source is enabled and above the threshold is notified. The first to claim gets the source's number, and
the pending bit is cleared. The handler serves the device and writes the number back. Only then does the gateway look at the line again.

The 30 rules are in [`requirements.sexp`](requirements.sexp), and [`contract-obligations.sexp`](contract-obligations.sexp) makes each a
promise to a board (contract `riscv-plic-v0`, version 0).

## What the source leaves open

Thirteen records carry the mark `composition_disposition "required"`: the board that composes the block has to answer each with exactly one
decision. `computer-lab-v0` has. The model alone makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `SOURCES` | how many sources there are, and which device each is | as many as the board says |
| `CONTEXTS` | how many contexts there are, and which hart and mode each is | as many as the board says |
| `PRIORITY-BITS`, `THRESHOLD-BITS` | which bits can be written | the low bits that the board says, the same everywhere |
| `REQUEST-EDGE` | whether a source is edge-triggered, and what becomes of further edges | every source is level-sensitive |
| `ENABLE-FIXED` | whether some enable bits are hardwired | none is |
| `NOTIFY-DELAY` | how soon a notification follows its cause | at once |
| `CLAIM-PRIORITY-0` | whether a claim returns a source of priority 0 | it does not |
| `COMPLETE-UNCLAIMED` | a completion of a source that was not claimed | nothing |
| `PENDING-WRITE` | a store to the pending bits | nothing, and it is counted |
| `ACCESS-OTHER` | an access of another width | refused |
| `RESERVED` | a reserved offset, or an absent source or context | reads 0, ignores the write, and counts it |
| `RESET` | what the registers hold after a reset | 0, so nothing interrupts before a program has set it up |

## State and scope

Beside its registers the model holds two bits for each source: the level of its line, and whether its gateway waits for a completion
([`state.sexp`](state.sexp)). Out of scope are message-signalled interrupts and targets that are no hart.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 30 rules: 17 the source states, 13 that a board has to answer |
| `contract-obligations.sexp` | the same 30 as promises, each with a positive and a negative check in `crates/semulith-board/src/plic/checks.rs` |
| `expectations/` | 22 steps in four files: from request to completion, the threshold, a completion that does not count, two contexts |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
| `registers.sexp` | where each register is, how wide it is and how it is accessed; a test compares it with the model |
