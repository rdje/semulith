# DOSSIER — `spi-nor-lab-v0` (EXPERIMENTAL)

A **serial flash memory**: the part beside a microcontroller that holds its programs. It hangs on a serial interface and is spoken to in
commands. Opened by `MCU-FE310.3` (`2026-12-29`, [`docs/tasks/MCU-FE310.md`](../../docs/tasks/MCU-FE310.md)) for the HiFive1 Rev B.

> **Claim scope.** EXPERIMENTAL. This dossier is the memory's contract, and its model is `crates/semulith-board/src/flash.rs`. It follows the data sheet of the
> W25Q128JV. The memory on the HiFive1 Rev B is an IS25LP032D by another maker, whose data sheet the project does not have yet
> (`REQ-FLASH-IS25LP032D`), so nothing here is a statement about that part. The expected reads were derived from the data sheet by hand,
> not read off the model.

## The source

Two ([`sources.sexp`](sources.sexp)). The first is the data sheet of the W25Q128JV, revision F. Its sections on how commands work, on the status, on the eighteen
commands below and on their times were read. Memories of this kind share these commands. What may differ from maker to maker is marked as open.

The second is the data sheet of the RP2040, which takes its programs from such a memory. It says how a read goes without its command, and how
that ends. The W25Q16JV beside it on a Raspberry Pi Pico has a data sheet of its own, which the project does not have yet (`REQ-FLASH-W25Q16JV`).

## The commands

| Command | What it does | Address over | Pause | Data over |
| --- | --- | --- | --- | --- |
| `03h` | reads | 1 line | none | 1 line |
| `0Bh` | reads | 1 line | 8 clocks | 1 line |
| `3Bh` | reads | 1 line | 8 clocks | 2 lines |
| `6Bh` | reads | 1 line | 8 clocks | 4 lines |
| `BBh` | reads | 2 lines | 4 clocks, for the mode bits | 2 lines |
| `EBh` | reads | 4 lines | 6 clocks, 2 of them for the mode bits | 4 lines |
| `05h` | gives the status | none | none | 1 line |
| `35h` | gives the second status, if the memory has one | none | none | 1 line |
| `06h` | enables writing | none | none | none |
| `04h` | disables writing | none | none | none |
| `02h` | programs up to 256 bytes | 1 line | none | 1 line |
| `20h` | erases 4 KiB | 1 line | none | none |
| `52h` | erases 32 KiB | 1 line | none | none |
| `D8h` | erases 64 KiB | 1 line | none | none |
| `C7h` or `60h` | erases everything | none | none | none |
| `66h` | allows a reset | none | none | none |
| `99h` | resets | none | none | none |

The code itself always comes over one line. An address has three bytes.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the memory has to answer each with exactly one
decision. Until one does, the model makes the choice on the right. The model is strict: a command in another form does nothing, and the
model counts it, so that a mistake in a program is noticed here and not on a board.

| Record | What is open | What the model does |
| --- | --- | --- |
| `MODES-OTHER` | a command in clock mode 1 or 2 | does nothing, and is counted |
| `END` | an address behind the end | counts from the start again |
| `MODE-BITS` | other mode bits | they are like Fxh |
| `GO-ON` | a read without its command | the memory of a board says so, and that of the HiFive1 Rev B has none: it does not look at the mode bits |
| `GO-ON-CUT` | a read that ends before its mode bits | changes nothing, and the next one needs no command either |
| `QUAD-ENABLE` | the commands over four lines | they work, as if the bit QE were set |
| `STATUS-2` | the second status register | the memory of a board says so, and that of the HiFive1 Rev B has none |
| `PAUSE-OTHER` | a read in another form | gives nothing, and is counted |
| `PROGRAM-OVER` | programming a byte that is not erased | turns ones into zeros, and never the other way |
| `PROGRAM-NOTHING` | 02h without data | does nothing, and writing stays enabled |
| `MORE` | a command without data that goes on | does nothing, and is counted |
| `TIMES` | the time of a write | the typical one, and 10 s for the whole memory, which has a quarter of the size |
| `RESET-BUSY` | a reset during a write | is ignored, and counted |
| `OTHER` | a command that is not among the eighteen | gets no answer, and is counted |
| `SIZE` | the size | 4 MiB |
| `NEW` | a memory that nobody has written | holds FFh everywhere |

## State and scope

The model holds the bytes, the latch that enables writing, and one time ([`state.sexp`](state.sexp)).

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 44 rules: 28 the data sheet states, 16 that a board has to answer |
| `contract-obligations.sexp` | the same 44 as promises, each with a positive and a negative check in `crates/semulith-board/src/flash/checks.rs` |
| `expectations/` | 17 steps in 4 files |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
