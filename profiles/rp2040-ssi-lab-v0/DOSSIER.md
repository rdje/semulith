# DOSSIER — `rp2040-ssi-lab-v0` (EXPERIMENTAL)

The **interface of the flash memory** of Raspberry Pi's RP2040, a DW_apb_ssi of Synopsys. Opened by `MCU-RP2040.2` (`2026-12-30`,
[`docs/tasks/MCU-RP2040.md`](../../docs/tasks/MCU-RP2040.md)): every
program of the Pico comes through it. A program can write frames and take the answers, and a read of the window of the flash memory makes a whole
transfer of its own.

## The block

Offsets from the block's base, which the chip puts at `0x1800_0000`. Each register is there three times more, at `+ 0x1000`, `+ 0x2000` and
`+ 0x3000`, where a write toggles, sets and clears single bits.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `ctrlr0` | the frame, its lines, and what a transfer does |
| `0x004` | `ctrlr1` | how many frames to receive, less one |
| `0x008` | `ssienr` | turns the block on |
| `0x00c` | `mwcr` | the controls of a protocol that is left out |
| `0x010` | `ser` | selects the memory |
| `0x014` | `baudr` | the cycles in a clock of the line |
| `0x018` | `txftlr` | the level at which the transmit queue interrupts |
| `0x01c` | `rxftlr` | that of the receive queue |
| `0x020` | `txflr` | the words in the transmit queue |
| `0x024` | `rxflr` | those in the receive queue |
| `0x028` | `sr` | the flags |
| `0x02c` | `imr` | which causes interrupt |
| `0x030` | `isr` | which are there and interrupt |
| `0x034` | `risr` | which causes there are |
| `0x038` | `txoicr` | clears TXOIR |
| `0x03c` | `rxoicr` | clears RXOIR |
| `0x040` | `rxuicr` | clears RXUIR |
| `0x044` | `msticr` | clears MSTIR |
| `0x048` | `icr` | clears all of them |
| `0x04c` | `dmacr` | the requests to the DMA controller |
| `0x050` | `dmatdlr` | the level at which it is asked to write |
| `0x054` | `dmardlr` | that at which it is asked to read |
| `0x058` | `idr` | which block this is |
| `0x05c` | `ssi_version_id` | its version |
| `0x060` to `0x0ec` | `dr0…35` | the data |
| `0x0f0` | `rx_sample_dly` | a delay of the receiver |
| `0x0f4` | `spi_ctrlr0` | instruction, address and pause of a transfer, and the command of a fetch |
| `0x0f8` | `txd_drive_edge` | when data is driven at the double rate |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/rp2040_ssi.rs`, and the rules that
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
| `SHORT-FRAME` | a frame of 1 to 3 bits | has so many |
| `BAUD-ODD` | an odd divider | counts as the even one below it |
| `START` | the cycle with which a transfer begins | the next edge of a clock that has run since the block was turned on |
| `TOGGLE-TIME` | how long the pin is up between two frames | no time |
| `IDLE-LEVEL` | the data line while nothing is sent | is low |
| `STOP-EARLY` | turning the block off during a transfer | ends it at once, and the last frame is lost |
| `SELECT-LATER` | clearing `SER` during a transfer | changes nothing before its end |
| `LOCKED` | a write to what describes the transfers while the block is on | is ignored, and counted |
| `STATUS-RESET` | the flags of an empty queue after a reset | are set |
| `STATUS-ERRORS` | `TXE` and `DCOL` of `SR` | read 0 |
| `OFF-WRITE` | a word that is written while the block is off | is lost, and counted |
| `OFF-READ` | a read of the data while it is off | is one of an empty queue |
| `EMPTY-OFF` | `TXEIR` while it is off | is 0 |
| `LEVEL-HIGH` | a level above 15 | is compared like the others |
| `CLEAR-LEVELS` | a read of `ICR` and the two causes that follow a queue | leaves them |
| `CLEAR-VALUE` | what a register reads that clears | 1 if it cleared something |
| `LANES-RESERVED` | `TRANS_TYPE` 3 | is 2 |
| `ADDRESS-WORDS` | an address in several words | the first word has its highest bits, and of all bits only the lowest count |
| `FULL-DUPLEX` | modes 0 and 3 with more than one line | 0 is 1, and 3 is 2 |
| `OTHER-FORMATS` | another protocol, or eight lines | nothing begins, the queue is emptied, and it is counted |
| `FETCH-ONE-LINE` | a fetch with one line | works |
| `FETCH-TIME` | the time of a fetch | one clock and its own, after a transfer that is under way |
| `FETCH-OFF` | a fetch while the block is off or has no clock | has no answer, and the bus reports an error |
| `FETCH-COMMAND` | an instruction of 4 or 16 bits in a fetch | the lowest four bits of the command, or eight zeros before it |
| `FETCH-FRAME` | a frame of fewer than 32 bits in a fetch | stands at the upper end of the word, below it are zeros |
| `DMA-LEVEL` | a burst to read with exactly `DMARDLR` words | is asked for |
| `DOUBLE-RATE` | data on both edges | the bits hold what is written, and do nothing |
| `SAMPLE-DELAY` | the delay of the receiver | the bits hold what is written, and do nothing |
| `LOOPBACK` | `SRL` | the receiver hears what is sent |

## State and scope

The model holds the controls, two queues of 16 words, and the transfer that is under way ([`state.sexp`](state.sexp)). It is given the cycles of
`clk_sys`, and speaks with whatever hangs on its lines. The cache that stands before it is a unit of its own.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 82 rules: 49 the data sheet states, 33 that a board has to answer |
| `contract-obligations.sexp` | the same 82 as promises, each with a positive and a negative check in `crates/semulith-board/src/rp2040_ssi/checks.rs` |
| `expectations/` | 16 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
