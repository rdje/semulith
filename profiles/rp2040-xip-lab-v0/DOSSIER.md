# DOSSIER — `rp2040-xip-lab-v0` (EXPERIMENTAL)

The **cache of the flash memory** of Raspberry Pi's RP2040. Opened by `MCU-RP2040.2` (`2026-12-30`,
[`docs/tasks/MCU-RP2040.md`](../../docs/tasks/MCU-RP2040.md)): the
place through which every instruction of a program in the flash memory comes. The memory itself sends a few bits in each
clock, and the cache hides that most of the time.

## The block

Offsets from the block's base, which the chip puts at `0x1400_0000`. Each register is there three times more, at `+ 0x1000`, `+ 0x2000` and
`+ 0x3000`, where a write toggles, sets and clears single bits.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `ctrl` | enables the cache, powers it down, and says what a wrong write does |
| `0x004` | `flush` | a 1 deletes all lines, and a read waits for the end |
| `0x008` | `stat` | the queue of the stream, and whether a flush is over |
| `0x00c` | `ctr_hit` | reads that the cache has answered |
| `0x010` | `ctr_acc` | all reads |
| `0x014` | `stream_addr` | where the next word of the stream is |
| `0x018` | `stream_ctr` | how many words are still to come |
| `0x01c` | `stream_fifo` | takes the oldest word of the stream |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/rp2040_xip.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/rp2040_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `ALIAS-READ` | a read at one of the three other places | an ordinary read |
| `ACCESS-OTHER` | a misaligned access, or one of more than 32 bits | refused |
| `RESERVED` | an offset that the map does not name | reads 0, ignores the write, and counts it |
| `RESERVED-BITS` | the reserved bits | read 0 and ignore writes |
| `FILL-ORDER` | the two words of a line | the lower one is read first, and the bus waits for both |
| `REPLACE` | the line that gives way | an empty one, or the one whose last use is longer ago |
| `FILL-AGAIN` | a read at `0x12...` of a line that is there | replaces it where it stands |
| `OFF-KEEPS` | lines, while `EN` is not set | are valid again afterwards |
| `DELETE-OFF` | a write at `0x10...` while `EN` is not set | deletes nothing |
| `UNANSWERED` | a read that the interface does not answer | is refused, and the chip says how |
| `SRAM-PLACE` | the lines in the memory at `0x15...` | the first line of each set in the lower half, the second one in the upper half |
| `POWER-UP` | the memory of the cache after a power-up | holds zeros |
| `FLUSH-TIME` | a flush | takes 1,025 cycles |
| `FLUSH-AGAIN` | a flush during a flush | begins anew |
| `FLUSH-OFF` | a flush while the cache is disabled or powered down | works as ever |
| `FLUSH-SRAM` | a write at `0x15...` during a flush | is done, and counted |
| `COUNT-SRAM` | accesses at `0x15...` | are not counted |
| `STREAM-CHANGE` | a write to `STREAM_ADDR` or `STREAM_CTR` while a stream runs | drops the read that is under way, and the stream goes on with what the registers hold |
| `STREAM-WAIT` | a read while one of the stream is under way | waits for it |
| `STREAM-BYPASS` | the pause after a read that did not ask the cache | is the same |
| `STREAM-CACHE` | the stream and the cache | do not know each other |
| `STREAM-FLUSH` | the stream during a flush | begins no read |
| `STREAM-ROOM` | the next word of the stream | is read when there is room for it |
| `FIFO-EMPTY` | a read of the empty queue | 0 |

## State and scope

The model holds the lines with their addresses, the counters, the stream with its queue, and the times that are still to pass
([`state.sexp`](state.sexp)). It asks the interface behind it for each word that it does not have.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 68 rules: 44 the data sheet states, 24 that a board has to answer |
| `contract-obligations.sexp` | the same 68 as promises, each with a positive and a negative check in `crates/semulith-board/src/rp2040_xip/checks.rs` |
| `expectations/` | 17 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
