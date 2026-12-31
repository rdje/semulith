# DOSSIER — `rp2350-bootram-lab-v0` (EXPERIMENTAL)

The **boot RAM** of Raspberry Pi's RP2350. Opened by `MCU-RP2350.2` (`2026-12-31`,
[`docs/tasks/MCU-RP2350.md`](../../docs/tasks/MCU-RP2350.md)): the
program in the chip's ROM keeps its data there, and the start code of the maker's library frees and takes its locks before `main` begins.

## The block

Offsets from the block's base, which the chip puts at `0x400E_0000`. Each register is there three times more, at `+ 0x1000`, `+ 0x2000` and
`+ 0x3000`, where a write toggles, sets and clears single bits.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x800` | `write_once0` | bits that stay set until a reset |
| `0x804` | `write_once1` | more of them |
| `0x808` | `bootlock_stat` | which locks are free |
| `0x80c` | `bootlock0` | the lock 0: a read takes it, a write releases it |
| `0x810` | `bootlock1` | the lock 1: a read takes it, a write releases it |
| `0x814` | `bootlock2` | the lock 2: a read takes it, a write releases it |
| `0x818` | `bootlock3` | the lock 3: a read takes it, a write releases it |
| `0x81c` | `bootlock4` | the lock 4: a read takes it, a write releases it |
| `0x820` | `bootlock5` | the lock 5: a read takes it, a write releases it |
| `0x824` | `bootlock6` | the lock 6: a read takes it, a write releases it |
| `0x828` | `bootlock7` | the lock 7: a read takes it, a write releases it |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/rp2350_bootram.rs`, and the rules that
all devices of the RP2040 and the RP2350 share are in `crates/semulith-board/src/rp2040_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `ALIAS-READ` | a read at one of the three other places | an ordinary read |
| `ACCESS-OTHER` | a misaligned access, or one of more than 32 bits | refused |
| `RESERVED` | an offset that the map does not name | reads 0, ignores the write, and counts it |
| `RESERVED-BITS` | the reserved bits | read 0 and ignore writes |
| `MEMORY-NARROW` | a narrow write to the memory | changes only the bytes that it names |
| `MEMORY-START` | the memory after a power-up and after a reset | 0, and unchanged |
| `ONCE-PLACE` | the bits that stay set, at the other places | at the one that toggles a 1 sets a bit, and at the one that clears nothing changes |
| `LOCK-PLACE` | a lock at another place | is taken by a read and released by a write there too |

## State and scope

The model holds the memory, the bits that stay set and the free locks ([`state.sexp`](state.sexp)). It does not know who asks: only the secure side, or
a RISC-V processor in machine mode, may reach it, and whoever composes the chip has to refuse the others.

The RP2040 has no such block.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 20 rules: 12 the data sheet states, 8 that a board has to answer |
| `contract-obligations.sexp` | the same 20 as promises, each with a positive and a negative check in `crates/semulith-board/src/rp2350_bootram/checks.rs` |
| `expectations/` | 11 steps in 2 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
