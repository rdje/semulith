# DOSSIER — `rp2350-qmi-lab-v0` (EXPERIMENTAL)

The **flash interface** of Raspberry Pi's RP2350, the QMI. Opened by `MCU-RP2350.2` (`2026-12-31`,
[`docs/tasks/MCU-RP2350.md`](../../docs/tasks/MCU-RP2350.md)): every
program of the Pico 2 comes through it. A read of a window makes a whole transfer of its own, and a program can send commands itself.

## The block

Offsets from the block's base, which the chip puts at `0x400D_0000`. Each register is there three times more, at `+ 0x1000`, `+ 0x2000` and
`+ 0x3000`, where a write toggles, sets and clears single bits.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `direct_csr` | the direct mode |
| `0x004` | `direct_tx` | a piece to send |
| `0x008` | `direct_rx` | what came with a piece |
| `0x00c` | `m0_timing` | the clock, and when a transfer goes on |
| `0x010` | `m0_rfmt` | the shape of a read |
| `0x014` | `m0_rcmd` | the command of a read |
| `0x018` | `m0_wfmt` | the shape of a write |
| `0x01c` | `m0_wcmd` | the command of a write |
| `0x020` | `m1_timing` | the clock, and when a transfer goes on |
| `0x024` | `m1_rfmt` | the shape of a read |
| `0x028` | `m1_rcmd` | the command of a read |
| `0x02c` | `m1_wfmt` | the shape of a write |
| `0x030` | `m1_wcmd` | the command of a write |
| `0x034` | `atrans0` | where a pane is, and how large |
| `0x038` | `atrans1` | where a pane is, and how large |
| `0x03c` | `atrans2` | where a pane is, and how large |
| `0x040` | `atrans3` | where a pane is, and how large |
| `0x044` | `atrans4` | where a pane is, and how large |
| `0x048` | `atrans5` | where a pane is, and how large |
| `0x04c` | `atrans6` | where a pane is, and how large |
| `0x050` | `atrans7` | where a pane is, and how large |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/rp2350_qmi.rs`, and the rules that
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
| `WIDTH-INVALID` | the code 3 for a number of lines | is four |
| `QUEUE-DEPTH` | how many pieces each queue takes | four |
| `RX-EMPTY` | a read of the empty receive queue | gives 0 |
| `QUEUE-PLACE` | a write to `DIRECT_TX` at the place that clears bits | sends 0; the other two send what the write brings |
| `DISABLE` | a piece on its way when `EN` is cleared | ends with its byte, and the others wait |
| `SUFFIX-LENGTH` | `SUFFIX_LEN` 1 and 3 | are 8 bits |
| `ACCESS-TIME` | the time of an access | is that of its clocks |
| `CHAIN-ADDRESS` | the addresses that follow each other | are those of the memory |
| `DIRECT-COOLDOWN` | a transfer that waits when `EN` is set | ends |
| `SIZE-LARGE` | a `SIZE` above 4 MiB | is 4 MiB |
| `FLAGS-RESET` | the flags of an empty queue after a reset | are set |

## State and scope

The model holds the registers, two short queues, the piece that is on its way, and where the last access ended ([`state.sexp`](state.sexp)). It speaks
with whatever hangs on its lines. The cache that stands before it is a unit of its own.

**Against the RP2040.** The older chip has a part of Synopsys here. Nothing of it is left: not one register is where it was. New are a second memory,
writes through the window, the translation of addresses, and transfers that serve several accesses.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 56 rules: 41 the data sheet states, 15 that a board has to answer |
| `contract-obligations.sexp` | the same 56 as promises, each with a positive and a negative check in `crates/semulith-board/src/rp2350_qmi/checks.rs` |
| `expectations/` | 18 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
