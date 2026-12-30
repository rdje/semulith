# DOSSIER — `nrf52833-uarte-lab-v0` (EXPERIMENTAL)

A **serial port** of Nordic's nRF52833, the chip of the micro:bit V2 (UARTE). Opened by `MCU-NRF52833.2` (`2026-12-30`,
[`docs/tasks/MCU-NRF52833.md`](../../docs/tasks/MCU-NRF52833.md)): with it a program
talks to the computer at the other end of the cable. It is the first device of the chip that reaches the memory by itself.

## The block

The chip has two ports, at `0x4000_2000` and at `0x4002_8000`. An older device without its own access to the memory shares the first address.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `startrx` | starts the receiver, or gives it the next buffer |
| `0x004` | `stoprx` | stops the receiver |
| `0x008` | `starttx` | sends a buffer |
| `0x00c` | `stoptx` | stops the transmitter |
| `0x02c` | `flushrx` | empties the queue |
| `0x100` | `cts` | CTS has become 0 |
| `0x104` | `ncts` | CTS has become 1 |
| `0x108` | `rxdrdy` | a byte has arrived |
| `0x110` | `endrx` | the receiver is done with a buffer |
| `0x11c` | `txdrdy` | a byte has been sent |
| `0x120` | `endtx` | a buffer has been sent |
| `0x124` | `error` | something was wrong on the line |
| `0x144` | `rxto` | the receiver has stopped |
| `0x14c` | `rxstarted` | the receiver begins with a buffer |
| `0x150` | `txstarted` | the transmitter begins with a buffer |
| `0x158` | `txstopped` | the transmitter has stopped |
| `0x200` | `shorts` | the next buffer, or the stop, after each buffer |
| `0x300` | `inten` | the events that interrupt |
| `0x304` | `intenset` | a 1 lets an event interrupt |
| `0x308` | `intenclr` | a 1 ends that |
| `0x480` | `errorsrc` | the errors that have happened |
| `0x500` | `enable` | 8 turns the port on |
| `0x508` | `pselrts` | the pin for RTS |
| `0x50c` | `pseltxd` | the pin for TXD |
| `0x510` | `pselcts` | the pin for CTS |
| `0x514` | `pselrxd` | the pin for RXD |
| `0x524` | `baudrate` | the speed |
| `0x534` | `rxdptr` | the address of the buffer for what arrives |
| `0x538` | `rxdmaxcnt` | its size |
| `0x53c` | `rxdamount` | the bytes in the last one |
| `0x544` | `txdptr` | the address of the buffer to be sent |
| `0x548` | `txdmaxcnt` | its size |
| `0x54c` | `txdamount` | the bytes of the last one |
| `0x56c` | `config` | flow control, parity and stop bits |

The expected reads in `expectations/` were derived from the product specification by hand, before a program ran. The model is `crates/semulith-board/src/nrf52833_uarte.rs`, and the rules that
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
| `SWITCH-OTHER` | another value than 0 and 8 in `ENABLE` | the port is off |
| `SWITCH-TASKS` | a task while the port is off | nothing |
| `SWITCH-BUSY` | a port that is turned off before it has stopped | stops at once and without an event, and its queue is empty |
| `PINS-WHEN` | another pin while the port is on | counts at once |
| `PINS-NONE` | RXD and CTS without a pin | RXD is 1, and CTS is 0 |
| `BAUD` | the length of a bit | 2^32 divided by `BAUDRATE`, without the remainder: this gives every actual rate of the table |
| `BAUD-OTHER` | a speed that is not in the table | the same rule, and 0 is like 1 |
| `PARITY-OTHER` | 1 to 6 in the field for the parity | no further bit |
| `CHANGE` | a new format or speed while a byte is on its way | counts from the next byte on |
| `START-TIME` | the time of a start | 16 cycles; the registers of a buffer to be sent are read at its beginning, and those of a buffer to be filled at its end |
| `FETCH-WHEN` | the time at which a byte is read from the memory | the first one when the start begins, and every other one when its first bit goes on the line |
| `AMOUNT-WHEN` | `AMOUNT` while a buffer is in use | has the number of the last one |
| `EMPTY` | a buffer of no bytes | ends as soon as it has started |
| `SEND-AGAIN` | `STARTTX` while a buffer is being sent | nothing |
| `STOP-BYTE` | the byte that is being sent at a `STOPTX` | is sent to its end |
| `CTS-FIRST` | CTS that is 1 when flow control is turned on | `NCTS` happens |
| `RTS-OFF` | RTS without flow control | 0 |
| `RECEIVE-AGAIN` | `STARTRX` while a buffer is being filled | nothing |
| `SAMPLE` | the time at which a bit is read | its middle; the byte is there in the middle of the first stop bit |
| `LINE-LOW` | a line that is 0 at the start, or only for a moment | is no beginning of a byte |
| `QUEUE-SIZE` | the size of the queue | six bytes |
| `RTS-AGAIN` | the end of a 1 on RTS | when the queue is empty |
| `STOP-START` | `STARTRX` after `STOPRX` | begins a buffer, and the receiver stops all the same |
| `FLUSH-WHEN` | `FLUSHRX` while the receiver runs | nothing |
| `FLUSH-EVENT` | `RXSTARTED` after a `FLUSHRX` | does not happen |
| `LOST-READY` | `RXDRDY` for a byte that is not kept | does not happen |
| `SECOND-STOP` | the second stop bit | is not looked at |
| `OUTSIDE` | a buffer outside the data RAM | a byte that goes there is lost, one from there is 0, and both are counted |

## State and scope

The model holds the registers, the two buffers, the byte on each line and the queue of the receiver ([`state.sexp`](state.sexp)). It works on levels: it
says which level its two outputs have, and is told those of its inputs.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 72 rules: 37 the product specification states, 35 that a board has to answer |
| `contract-obligations.sexp` | the same 72 as promises, each with a positive and a negative check in `crates/semulith-board/src/nrf52833_uarte/checks.rs` |
| `expectations/` | 20 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
