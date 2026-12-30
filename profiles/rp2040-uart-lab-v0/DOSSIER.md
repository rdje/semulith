# DOSSIER — `rp2040-uart-lab-v0` (EXPERIMENTAL)

The **serial port** of Raspberry Pi's RP2040, Arm's PrimeCell UART (PL011) in its revision r1p5. Opened by `MCU-RP2040.2` (`2026-12-30`,
[`docs/tasks/MCU-RP2040.md`](../../docs/tasks/MCU-RP2040.md)): the
way in which most programs on the Pico say their first word. The model works with levels: it says which level its transmit pin has in each cycle, and
reads each bit of its receive pin from three samples.

## The block

Offsets from the block's base, which the chip puts at `0x4003_4000` and once more at `0x4003_8000`. Each register is there three times more, at `+ 0x1000`, `+ 0x2000` and
`+ 0x3000`, where a write toggles, sets and clears single bits.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `uartdr` | a character that was received, and one to send |
| `0x004` | `uartrsr` | the errors of the character that was read last |
| `0x018` | `uartfr` | the state of the queues and of the line |
| `0x020` | `uartilpr` | for infrared light, which the chip does not support |
| `0x024` | `uartibrd` | the whole part of the divisor |
| `0x028` | `uartfbrd` | its fraction, in steps of 1/64 |
| `0x02c` | `uartlcr_h` | the format of a character, the queues, and a break |
| `0x030` | `uartcr` | what is on, and the flow control |
| `0x034` | `uartifls` | the levels of the queues |
| `0x038` | `uartimsc` | which causes interrupt |
| `0x03c` | `uartris` | which causes there are |
| `0x040` | `uartmis` | which are both |
| `0x044` | `uarticr` | clears causes |
| `0x048` | `uartdmacr` | the requests to the DMA controller |
| `0xfe0` | `uartperiphid0` | which block this is, and its revision |
| `0xfe4` | `uartperiphid1` | which block this is, and its revision |
| `0xfe8` | `uartperiphid2` | which block this is, and its revision |
| `0xfec` | `uartperiphid3` | which block this is, and its revision |
| `0xff0` | `uartpcellid0` | that this is one of Arm's PrimeCells |
| `0xff4` | `uartpcellid1` | that this is one of Arm's PrimeCells |
| `0xff8` | `uartpcellid2` | that this is one of Arm's PrimeCells |
| `0xffc` | `uartpcellid3` | that this is one of Arm's PrimeCells |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/rp2040_uart.rs`, and the rules that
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
| `BAUD-PATTERN` | the cycles of the pulses | each comes with the first cycle that is not earlier than its multiple of the divisor |
| `BAUD-RANGE` | a divisor below 1, or above 65535 | no pulses; it counts as it is |
| `BAUD-BOTH` | a new divisor while characters go both ways | waits until neither direction has one |
| `CHANGE` | a new format while a character is on its way | counts for the next one |
| `SEND-START` | a character that finds the port free | begins with the next pulse |
| `FULL` | a character without room | is lost, and counted |
| `FLUSH-OTHER` | clearing `FEN` | empties the receive queue too, and changes no interrupt |
| `BREAK-QUEUE` | the transmit queue during a break | waits |
| `RECEIVE-TIME` | when a character is there | with the last sample of its first stop bit |
| `RECEIVE-EMPTY` | a read of `UARTDR` without a character | 0 |
| `RECEIVE-AFTER` | a line that is 0 when no character has begun | has to be 1 first |
| `BREAK-OTHER` | the other errors of a break | `FE`, and `PE` if the parity bit is wrong |
| `LOST-ERRORS` | the errors of a lost character | are lost with it |
| `OVERRUN-CLEAR` | a write to `UARTRSR` | leaves what the next character is to say |
| `RTS-SINGLE` | `nUARTRTS` without the queues | low while the single room is empty |
| `LEVEL-RESERVED` | the codes 5 to 7 of a level | 7/8 |
| `LEVEL-CHANGE` | a new level alone | sets and clears nothing |
| `RECEIVE-AGAIN` | a character above the level | sets nothing |
| `SINGLE-INTERRUPT` | a character that goes past the empty room | sets the transmit interrupt |
| `TIMEOUT-LATE` | the time while the mask is not set | passes, so that the time-out may show as soon as the mask is set |
| `TIMEOUT-AGAIN` | what begins a new period | only a character that is received |
| `CLEAR-READ` | a read of `UARTICR` | 0 |
| `WRITE-PLACE` | a write to `UARTDR`, `UARTRSR` or `UARTICR` at another place | the data is taken as it is |
| `LOOPBACK-PIN` | the pins during a loopback | show what the port sends |
| `MODEM` | the modem signals without a pin | the outputs hold what is written; the inputs read 0 and never change |
| `IRDA` | the infrared mode | the bits hold what is written, and do nothing |
| `DMA-LEVEL` | a burst exactly at the level | is asked for |

## State and scope

The model holds the controls, two queues of 32 characters, and the two characters on the wires ([`state.sexp`](state.sexp)). It is given the
cycles of `clk_peri` and the levels of its inputs.

There are two sources. The section of the data sheet is an excerpt of Arm's manual, and some rules stand only in the original.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 79 rules: 48 the data sheet states, 31 that a board has to answer |
| `contract-obligations.sexp` | the same 79 as promises, each with a positive and a negative check in `crates/semulith-board/src/rp2040_uart/checks.rs` |
| `expectations/` | 26 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
