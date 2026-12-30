# DOSSIER — `nrf52833-uart-lab-v0` (EXPERIMENTAL)

The **older serial port** of Nordic's nRF52833, the chip of the micro:bit V2 (UART). Opened by `MCU-NRF52833.2` (`2026-12-30`,
[`docs/tasks/MCU-NRF52833.md`](../../docs/tasks/MCU-NRF52833.md)): Nordic calls it deprecated, and
many programs use it all the same: it needs no buffer in the memory.

## The block

It is at `0x4000_2000`. A newer port that reaches the memory by itself has the same address and is a unit of its own. A program uses one of the two.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `startrx` | starts the receiver |
| `0x004` | `stoprx` | stops the receiver |
| `0x008` | `starttx` | starts the transmitter |
| `0x00c` | `stoptx` | stops the transmitter at once |
| `0x01c` | `suspend` | stops both after the byte that is on its way |
| `0x100` | `cts` | CTS has become 0 |
| `0x104` | `ncts` | CTS has become 1 |
| `0x108` | `rxdrdy` | a byte is in RXD |
| `0x11c` | `txdrdy` | a byte has been sent |
| `0x124` | `error` | something was wrong on the line |
| `0x144` | `rxto` | the receiver has stopped |
| `0x200` | `shorts` | the receiver starts and stops with CTS |
| `0x304` | `intenset` | a 1 lets an event interrupt |
| `0x308` | `intenclr` | a 1 ends that |
| `0x480` | `errorsrc` | the errors that have happened |
| `0x500` | `enable` | 4 turns the port on |
| `0x508` | `pselrts` | the pin for RTS |
| `0x50c` | `pseltxd` | the pin for TXD |
| `0x510` | `pselcts` | the pin for CTS |
| `0x514` | `pselrxd` | the pin for RXD |
| `0x518` | `rxd` | the byte that has arrived; the next one follows |
| `0x51c` | `txd` | the byte to be sent |
| `0x524` | `baudrate` | the speed |
| `0x56c` | `config` | flow control, parity and stop bits |

The expected reads in `expectations/` were derived from the product specification by hand, before a program ran. The model is `crates/semulith-board/src/nrf52833_uart.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/nrf52_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `TASK-OTHER` | a write of another value than 1 to a task | starts nothing |
| `TASK-READ` | a read of a task | 0 |
| `EVENT-OTHER` | a write of another value than 0 to an event | is ignored |
| `INTERRUPT-END` | the end of a request | with the store that clears its event or disables it |
| `ACCESS-OTHER` | a misaligned access, or not one of 32 bits | refused |
| `RESERVED` | an offset that the overview does not name | reads 0, ignores the write, and counts it |
| `RESERVED-BITS` | the reserved bits | read 0 and ignore writes; those of the registers for pins keep what is written |
| `SWITCH-OTHER` | another value than 0 and 4 in `ENABLE` | the port is off |
| `SWITCH-TASKS` | a task or a byte while the port is off | nothing |
| `SWITCH-BUSY` | a port that is turned off before it has stopped | stops at once and without an event, and its queue is empty |
| `PINS-WHEN` | another pin while the port is on | counts at once |
| `PINS-NONE` | RXD and CTS without a pin | RXD is 1, and CTS is 0 |
| `BAUD` | the length of a bit | 2^32 divided by `BAUDRATE`, without the remainder: this gives every actual rate of the table |
| `BAUD-OTHER` | a speed that is not in the table | the same rule, and 0 is like 1 |
| `FRAME` | the order of the bits | the lowest one first, as in the newer port |
| `PARITY-OTHER` | 1 to 6 in the field for the parity | no further bit |
| `CHANGE` | a new format or speed while a byte is on its way | counts from the next byte on |
| `START-TIME` | the time of a start | 16 cycles |
| `SEND-EARLY` | a byte that is written before the last one has been sent | is lost, and counted |
| `SEND-OFF` | a byte that is written while the transmitter is stopped | is lost, and counted |
| `SEND-AGAIN` | `STARTTX` while the transmitter works | nothing |
| `STOP-BYTE` | a byte that `STOPTX` cuts off | the line is 1 at once, and `TXDRDY` does not happen |
| `CTS-FIRST` | CTS that is 1 when flow control is turned on | `NCTS` happens |
| `RTS-OFF` | RTS without flow control | 0 |
| `RECEIVE-AGAIN` | `STARTRX` while the receiver works | nothing |
| `READ-EMPTY` | a read of `RXD` while no byte is there | the last byte once more |
| `READ-WHEN` | the next `RXDRDY` after a read | happens with the read |
| `OVERRUN-WHICH` | the byte that is lost for want of room | the last of the six: the new one takes its place when it is complete |
| `STOP-TIME` | the time from `STOPRX` to `RXTO` | that of four bytes, as in the newer port |
| `STOPPED` | `STOPRX` while the receiver is stopped | `RXTO` happens |
| `STOP-START` | `STARTRX` between `STOPRX` and `RXTO` | the receiver goes on, and `RXTO` does not happen |
| `SUSPEND-BYTE` | a byte that CTS keeps back at a `SUSPEND` | is sent after the next `STARTTX` |
| `SUSPEND-START` | `STARTTX` after a `SUSPEND` while a byte is on its way | takes it back |
| `SAMPLE` | the time at which a bit is read | its middle; the byte is there in the middle of the first stop bit |
| `LINE-LOW` | a line that is 0 at the start, or only for a moment | is no beginning of a byte |
| `PARITY-BYTE` | a byte with a wrong parity | comes to `RXD` |
| `FRAMING-BYTE` | a byte with a wrong stop bit | does not come to `RXD` |
| `SECOND-STOP` | the second stop bit | is not looked at |
| `ERRORS-GO-ON` | the receiver after an error | goes on |
| `ERRORS-CLEAR` | a write to `ERRORSRC` | a 1 clears a bit, and a 0 leaves it |
| `SEND-READ` | a read of `TXD` | 0 |

## State and scope

The model holds the registers, the byte on each line, one that waits to be sent, and the queue of the receiver ([`state.sexp`](state.sexp)). It works on
levels: it says which level its two outputs have, and is told those of its inputs. How a byte stands on a line is the same as in the newer port, and in one file.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 73 rules: 32 the product specification states, 41 that a board has to answer |
| `contract-obligations.sexp` | the same 73 as promises, each with a positive and a negative check in `crates/semulith-board/src/nrf52833_uart/checks.rs` |
| `expectations/` | 21 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
