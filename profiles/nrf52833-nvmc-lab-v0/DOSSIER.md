# DOSSIER — `nrf52833-nvmc-lab-v0` (EXPERIMENTAL)

The **flash** of Nordic's nRF52833, the chip of the micro:bit V2, and its controller (NVMC). Opened by `MCU-NRF52833.2` (`2026-12-30`,
[`docs/tasks/MCU-NRF52833.md`](../../docs/tasks/MCU-NRF52833.md)): a program stands there,
and a program can keep something there for the time without a battery.

## The block

The flash has 512 KiB, from `0x0000_0000` on. The controller stands at `0x4001_e000`.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x400` | `ready` | no operation goes on |
| `0x408` | `readynext` | a further word can be stored |
| `0x504` | `config` | what is enabled: 1 writing, 2 erasing |
| `0x508` | `erasepage` | erases a page |
| `0x50c` | `eraseall` | a 1 erases everything |
| `0x510` | `erasepcr0` | erases a page, for old programs |
| `0x514` | `eraseuicr` | a 1 erases the user's settings |
| `0x518` | `erasepagepartial` | erases a page for a part of the time |
| `0x51c` | `erasepagepartialcfg` | the length of a part in milliseconds |
| `0x540` | `icachecnf` | the cache and its counters |
| `0x548` | `ihit` | instructions from the cache |
| `0x54c` | `imiss` | instructions from the flash |

The expected reads in `expectations/` were derived from the product specification by hand, before a program ran. The model is `crates/semulith-board/src/nrf52833_nvmc.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/nrf52_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `ACCESS-OTHER` | a misaligned access, or not one of 32 bits | refused |
| `RESERVED` | an offset that the overview does not name | reads 0, ignores the write, and counts it |
| `RESERVED-BITS` | the reserved bits | read 0 and ignore writes |
| `WRITE-DISABLED` | a store while writing is not enabled | nothing |
| `WRITE-OFTEN` | a third write to a word | like the first two |
| `TIMES` | the time of an operation | always the greatest one |
| `WRITE-THIRD` | a store while `READYNEXT` is 0 | the processor waits until it can be taken |
| `NEXT-ERASE` | `READYNEXT` during an erase | 0 |
| `WHEN` | the moment at which the content changes | the end of the operation |
| `ERASE-INSIDE` | an address inside of a page | stands for its page |
| `ERASE-OUTSIDE` | an erase outside the flash | nothing |
| `ERASE-DISABLED` | an erase that is not enabled | nothing |
| `ERASE-BUSY` | an erase during an operation | nothing |
| `ERASE-READ` | a read of a register for an erase | 0 |
| `LOW-LATE` | a supply that falls during an operation | the operation goes on |
| `PART-CONTENT` | a page after a part of its erase | reads as before |
| `PART-TOTAL` | the sum of the parts | is 0 after every complete erase, and nothing else changes it |
| `PART-ZERO` | a part of 0 ms | nothing |
| `CONFIG-THREE` | 3 in `CONFIG` | enables nothing |
| `CONFIG-BUSY` | another `CONFIG` during an operation | the operation goes on |
| `CACHE-SHAPE` | the lines of the cache | 128 lines of 16 bytes, chosen by the address |
| `COUNT-WRITE` | another value than 0 for a counter | is ignored |
| `COUNT-OFF` | counting without the cache | nothing is counted |
| `RESET-BUSY` | a reset during an operation | its word or page stays as it was |

## State and scope

The model holds the memory itself, the user's settings twice (as they are stored, and as they count), and the operation that goes on with the
cycles that are left ([`state.sexp`](state.sexp)). It says when a processor has to wait or gets a hard fault.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 49 rules: 25 the product specification states, 24 that a board has to answer |
| `contract-obligations.sexp` | the same 49 as promises, each with a positive and a negative check in `crates/semulith-board/src/nrf52833_nvmc/checks.rs` |
| `expectations/` | 14 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
