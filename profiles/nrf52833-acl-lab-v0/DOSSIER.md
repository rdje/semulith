# DOSSIER — `nrf52833-acl-lab-v0` (EXPERIMENTAL)

The **access control lists** (ACL) of Nordic's nRF52833, the chip of the micro:bit V2. Opened by `MCU-NRF52833.2` (`2026-12-30`,
[`docs/tasks/MCU-NRF52833.md`](../../docs/tasks/MCU-NRF52833.md)): a program
that starts first protects parts of the flash from all that run after it.

## The block

They stand at `0x4001_e000`, together with the controller of the flash, from the offset 0x800 on.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x800 + 0x10 n` | `addr` of region n | where region n begins |
| `0x804 + 0x10 n` | `size` of region n | how many bytes it has |
| `0x808 + 0x10 n` | `perm` of region n | what it forbids: 2 writing and erasing, 4 reading and executing |

The expected reads in `expectations/` were derived from the product specification by hand, before a program ran. The model is `crates/semulith-board/src/nrf52833_acl.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/nrf52_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `ACCESS-OTHER` | a misaligned access, or not one of 32 bits | refused |
| `RESERVED` | an offset that the overview does not name | reads 0, ignores the write, and counts it |
| `RESERVED-BITS` | the reserved bits | read 0 and ignore writes |
| `ERASE-ANSWER` | a forbidden erase | the store that asks for it ends in a bus fault |
| `ERASE-ALL` | an erase of the whole flash | is forbidden while a region forbids writing |
| `PERM-ONCE` | a second write to `PERM` | is ignored as a whole |
| `SIZE-ODD` | a size that is not one of whole pages | protects nothing |
| `SIZE-GREAT` | a size of more than 256 KiB | protects nothing |
| `BEHIND` | a region that reaches behind the flash | protects its pages in the flash |
| `OVERLAP` | a page of two regions | what one of them forbids is forbidden |
| `DEBUG-ERASE` | a forbidden erase by a debugger | nothing |

## State and scope

The model holds the registers of the eight regions and the cycles until each of them counts ([`state.sexp`](state.sexp)). It is asked before every
access to the flash, and says whether it is allowed, or what comes in its place.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 29 rules: 18 the product specification states, 11 that a board has to answer |
| `contract-obligations.sexp` | the same 29 as promises, each with a positive and a negative check in `crates/semulith-board/src/nrf52833_acl/checks.rs` |
| `expectations/` | 8 steps in 2 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
