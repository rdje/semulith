# DOSSIER — `sifive-test-lab-v0` (EXPERIMENTAL)

The fifth device unit: the **test finisher**, by which a program ends its own run and says how it went. QEMU's RISC-V machine has one at
`0x0010_0000`, and [archogen](../../docs/ARCHOGEN_INTEGRATION.md)'s first machine is described from it. No real board has one. Opened by
`P5-BOARD.15` (`2026-12-24`, [`docs/tasks/P5-BOARD.md`](../../docs/tasks/P5-BOARD.md)).

> **Claim scope.** EXPERIMENTAL. This dossier is the device's contract, and its model is `crates/semulith-board/src/finisher.rs`.
> [`virtboard-lab-v0`](../virtboard-lab-v0/DOSSIER.md) composes it. The expected accesses were derived from the
> sources before the model existed.

## The sources

Two files of QEMU at one commit ([`sources.sexp`](sources.sexp)): the device and its header. SiFive published no document of it that is held
here, so this unit describes one implementation and claims no more. The files are under the GPL, version 2 or later. The dossier states what the
device does in its own words, and the model is written from the dossier.

## The register contract

One register, at offset 0 of a region of `0x1000` bytes. It is only written; every read returns 0.

| Bits 0 to 15 | Asks the machine to | Bits 16 to 31 |
| --- | --- | --- |
| `0x5555` | end the run | the exit status |
| `0x3333` | end the run as a failure | the exit status |
| `0x7777` | reset | no effect |
| any other | do nothing | no effect |

So a program that fails with code 2 stores `0x0002_3333`. The device takes accesses of 2 and of 4 bytes, and a 2-byte write has the code 0. The
13 rules are in [`requirements.sexp`](requirements.sexp), and [`contract-obligations.sexp`](contract-obligations.sexp) makes each a promise to a
board (contract `sifive-test-v0`, version 0).

## What the sources leave open

Three records carry the mark `composition_disposition "required"`: the board that composes the device has to answer each with exactly one
decision. `virtboard-lab-v0` has. The model alone makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `RESET-REACH` | what the machine's reset sets back | the reset reaches this device: its request is over |
| `WIDTH-OTHER` | an access of 1 or 8 bytes, or a misaligned one | it is refused, and asks for nothing |
| `STOP` | what the program still does after it has asked | the first request counts; the board says when it stops |

## State and scope

The model holds one request until the board acts on it, and counts the writes that asked for nothing, for its user
([`state.sexp`](state.sexp)). The device has no interrupt and no clock. Its address is the machine's.

## Status

Its book is [`docs/models/sifive-test-lab-v0/`](../../docs/models/sifive-test-lab-v0/src/introduction.md).

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 13 rules: 10 the sources state, 3 that a board has to answer |
| `contract-obligations.sexp` | the same 13 as promises, each with a positive and a negative check in `crates/semulith-board/src/finisher/checks.rs` |
| `expectations/` | nine writes and what each asks for |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pins, the state, the decisions, the release identity |
| `registers.sexp` | where each register is, how wide it is and how it is accessed; a test compares it with the model |
