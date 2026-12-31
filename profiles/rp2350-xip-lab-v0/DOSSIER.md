# DOSSIER — `rp2350-xip-lab-v0` (EXPERIMENTAL)

The **cache of the external memories** of Raspberry Pi's RP2350. Opened by `MCU-RP2350.2` (`2026-12-31`,
[`docs/tasks/MCU-RP2350.md`](../../docs/tasks/MCU-RP2350.md)): the
place through which every instruction of a program in the flash memory comes. A memory outside the chip sends a few bits in each
clock, and the cache hides that most of the time.

## The block

Offsets from the block's base, which the chip puts at `0x400C_8000`. Each register is there three times more, at `+ 0x1000`, `+ 0x2000` and
`+ 0x3000`, where a write toggles, sets and clears single bits.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `ctrl` | who uses the cache and the windows, and which memory may be written |
| `0x008` | `stat` | the queue of the stream |
| `0x00c` | `ctr_hit` | accesses that the cache has done |
| `0x010` | `ctr_acc` | all accesses |
| `0x014` | `stream_addr` | where the next word of the stream is |
| `0x018` | `stream_ctr` | how many words are still to come |
| `0x01c` | `stream_fifo` | takes the oldest word of the stream |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/rp2350_xip.rs`, and the rules that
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
| `UPPER-HALF` | an access behind the first 32 MiB that finds no line | is refused |
| `EVICT-ORDER` | the line that gives way | an empty one, or else one by a sequence that is the same in each run |
| `MAINT-READ` | a read in the window of maintenance | gives 0 |
| `MAINT-OTHER` | the operations 4, 5 and 6 | do nothing |
| `MAINT-OFF` | maintenance while the cache is disabled, or powered down | works while it is disabled, and does nothing while it is powered down |
| `SPLIT-MAINT` | maintenance while the ways are split | reaches the own way alone |
| `CLEAN-ERROR` | a line that its memory does not take, or that no memory has | stays as it is, and the access is refused |
| `HIT-UNDER-MISS` | a hit during another access | waits for nobody |
| `COUNT-OTHER` | maintenance, and an access that is refused | are not counted |
| `STREAM-CHANGE` | a write to `STREAM_ADDR` or `STREAM_CTR` while a stream runs | drops the read that is under way, and the stream goes on with what the registers hold |
| `STREAM-WAIT` | an access while a read of the stream is under way | waits for it |
| `STREAM-CACHE` | the stream and the cache | do not know each other |
| `STREAM-ERROR` | a stream without an answer | asks again |
| `FIFO-EMPTY` | a read of the empty queue | gives 0 |
| `POWER-UP` | the lines after a power-up | are invalid, and hold zeros |

## State and scope

The model holds the lines with their states and addresses, the counters, the stream with its queue, and two times that are still to pass
([`state.sexp`](state.sexp)). It asks the flash interface behind it for each line that it does not have.

**Against the RP2040.** Lines can be written now, and go to their memory later. There is no register that flushes the cache: a program writes to a
window of its own, once for each line. The memory of the cache has no window of its own any more; lines are pinned instead. Which line gives way is left
to chance. Every revision of the chip has a fault: a clean by set and way moves a changed line to another address. The model has it too.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 68 rules: 49 the data sheet states, 19 that a board has to answer |
| `contract-obligations.sexp` | the same 68 as promises, each with a positive and a negative check in `crates/semulith-board/src/rp2350_xip/checks.rs` |
| `expectations/` | 20 steps in 4 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
