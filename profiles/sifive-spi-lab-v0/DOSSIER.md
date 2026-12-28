# DOSSIER — `sifive-spi-lab-v0` (EXPERIMENTAL)

A **serial interface** (SPI) of SiFive's FE310-G002: it exchanges short frames with devices on its lines, and shows a flash memory as if
it were memory. Opened by `MCU-FE310.2` (`2026-12-28`, [`docs/tasks/MCU-FE310.md`](../../docs/tasks/MCU-FE310.md)). The chip has three, and
behind the first is the flash from which it starts its programs.

> **Claim scope.** EXPERIMENTAL. This dossier is the block's contract, and its model is `crates/semulith-board/src/spi.rs`. No board composes it
> yet. The expected reads were derived from the manual by hand, not read off the model.

## The source

One ([`sources.sexp`](sources.sexp)): chapter 19 of the FE310-G002 manual v1p7, read whole.

## The register contract

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `sckdiv` | the divisor of the serial clock |
| `0x004` | `sckmode` | its phase and polarity |
| `0x010` | `csid` | which chip-select pin moves |
| `0x014` | `csdef` | the levels of the pins at rest |
| `0x018` | `csmode` | how the pin moves |
| `0x028` | `delay0` | the delays between the pin and the clock |
| `0x02c` | `delay1` | the delays between frames |
| `0x038` | `extradel` | a delay for sampling, in cycles |
| `0x03c` | `sampledel` | a delay for sampling, in stages |
| `0x040` | `fmt` | the form of a frame |
| `0x048` | `txdata` | the queue of frames to be sent |
| `0x04c` | `rxdata` | the queue of answers |
| `0x050` | `txmark` | the mark of the first queue |
| `0x054` | `rxmark` | the mark of the second queue |
| `0x060` | `fctrl` | shows the flash |
| `0x064` | `ffmt` | the form of a command to the flash |
| `0x070` | `ie` | the interrupt enables |
| `0x074` | `ip` | the interrupts that are pending |

`fctrl` and `ffmt` are there only in the first of the three. The model takes the number of pins, the flash and the depth of the queues when
it is made.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `ACCESS-OTHER` | an access of another width | refused |
| `RESERVED` | an offset without a register | reads 0, ignores the write, and counts it |
| `RESERVED-BITS` | the reserved bits | read 0 and ignore writes |
| `QUEUES-RESET` | the queues after a reset | empty |
| `DEPTH` | how many frames a queue holds | a parameter of the block |
| `HOLD-RELEASE` | when a held pin goes back | with the next cycle |
| `FRAME-TIME` | when a frame leaves its queue, and when its answer arrives | when it begins, and with the last edge |
| `VALUES` | values that no table has | 3 as 0 for a protocol, 1 as 0 for `csmode`, at most 8 bits, at most 4 bytes of address |
| `LANES` | the order of the bits on two and four lines | that of one line, and the last period may be short |
| `RXDATA-EMPTY` | the data of an empty queue | 0 |
| `RX-FULL` | an answer for a full queue | it is lost |
| `WATERMARK-EQUAL` | a raised bit when the queue is at the mark | it falls |
| `INTERLOCK-READS` | a register whose new value is not in force yet | reads the new value; marks and enables act at once |
| `FLASH-ADDRESS` | the address that the flash gets | the offset in the window, its highest byte first |
| `FLASH-PAD-REST` | the idle periods after the first 8 bits | nothing is driven |
| `FLASH-SEQUENTIAL-END` | the end of a long read command | a read elsewhere, or a register that gets another value |
| `FLASH-QUEUE` | frames in the queue while the flash is shown | they wait |
| `FLASH-SELECT` | `csmode` for a read of the window | does not matter |
| `FLASH-WIDTH` | the widths of such a read | 8, 16 and 32 bits; wider ones are refused |
| `FLASH-TIME` | the time that it takes | none |

## State and scope

The model holds the registers, two queues, the settings in force and the transfer under way ([`state.sexp`](state.sexp)). It exchanges whole
frames with what is on the lines, not single bits.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 54 rules: 34 the manual states, 20 that a board has to answer |
| `contract-obligations.sexp` | the same 54 as promises, each with a positive and a negative check in `crates/semulith-board/src/spi/checks.rs` |
| `expectations/` | 19 steps in 4 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
