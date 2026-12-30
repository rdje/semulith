# DOSSIER — `nrf52833-twim-lab-v0` (EXPERIMENTAL)

The **two-wire master** of Nordic's nRF52833, the chip of the micro:bit V2 (TWIM). Opened by `MCU-NRF52833.2` (`2026-12-30`,
[`docs/tasks/MCU-NRF52833.md`](../../docs/tasks/MCU-NRF52833.md)): on the
micro:bit the motion sensor and the compass are at the other end of its two wires.

## The block

The chip has two such masters, at `0x4000_3000` and `0x4000_4000`. Each shares its address with other devices for such wires, and a program turns on one of
them. A master reads what it sends from the data RAM and stores there what it gets, without the processor.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `startrx` | reads from the other device |
| `0x008` | `starttx` | writes to it |
| `0x014` | `stop` | ends the transfer |
| `0x01c` | `suspend` | holds it back |
| `0x020` | `resume` | lets it go on |
| `0x104` | `stopped` | the transfer has ended |
| `0x124` | `error` | nobody has answered |
| `0x148` | `suspended` | the transfer is held back |
| `0x14c` | `rxstarted` | a buffer begins to be filled |
| `0x150` | `txstarted` | a buffer begins to be sent |
| `0x15c` | `lastrx` | the last byte begins to arrive |
| `0x160` | `lasttx` | the last byte begins to be sent |
| `0x200` | `shorts` | what comes after the last byte |
| `0x300` | `inten` | the events that interrupt |
| `0x304` | `intenset` | a 1 lets an event interrupt |
| `0x308` | `intenclr` | a 1 ends that |
| `0x4c4` | `errorsrc` | the errors that have happened |
| `0x500` | `enable` | 6 turns the master on |
| `0x508` | `pselscl` | the pin for SCL |
| `0x50c` | `pselsda` | the pin for SDA |
| `0x524` | `frequency` | the speed |
| `0x534` | `rxdptr` | the address of the buffer for what is read |
| `0x538` | `rxdmaxcnt` | its size |
| `0x53c` | `rxdamount` | the bytes in the last one |
| `0x540` | `rxdlist` | buffers one behind the other |
| `0x544` | `txdptr` | the address of the buffer to be written |
| `0x548` | `txdmaxcnt` | its size |
| `0x54c` | `txdamount` | the bytes of the last one |
| `0x550` | `txdlist` | buffers one behind the other |
| `0x588` | `address` | the address of the other device |

The expected reads in `expectations/` were derived from the product specification by hand, before a program ran. The model is `crates/semulith-board/src/nrf52833_twim.rs`, and the rules that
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
| `SWITCH-OTHER` | another value than 0 and 6 in `ENABLE` | the master is off |
| `SWITCH-TASKS` | a task while the master is off | nothing |
| `SWITCH-BUSY` | a master that is turned off before it has stopped | lets both lines go at once, without an event |
| `PINS-WHEN` | another pin while the master is on | counts at once |
| `PINS-NONE` | a line without a pin | is 1 whenever the master lets it go |
| `FRAME` | the order of the bits | the highest one first, as on every I2C bus |
| `ADDRESS-WHEN` | the time at which `ADDRESS` is read | with the START condition |
| `BIT` | the length of a bit | 2^32 divided by `FREQUENCY`, without the remainder: this gives the three rates of the table |
| `BIT-OTHER` | a speed that is not in the table | the same rule, 0 is like 1, and no bit is shorter than 20 cycles |
| `CLOCK` | SCL within a bit | 0 in the first half, and 1 in the second |
| `CHANGE` | another speed during a transfer | counts from the next half of a bit on |
| `TIMING-EXACT` | the times around SDA | SDA changes 8 cycles after SCL has fallen; SCL falls a bit after a START condition; a STOP condition comes half a bit after SCL has risen, and the next START condition half a bit and 14 cycles later |
| `START-TIME` | the time of a start | 24 cycles |
| `STARTED-WHEN` | `TXSTARTED` and `RXSTARTED` | happen with the START condition; the registers are read then |
| `WAIT` | the lines while the master waits for a task | SCL is 0 |
| `STOP-READ` | `STOP` while a byte arrives | makes it the last one: it is stored, and answered with a 1 |
| `STOP-LATE` | `STOP` during the answer to a byte, or before the first one | one byte more is read |
| `STOP-EARLY` | `STOP` before the address has been sent | counts after the address |
| `STOP-IDLE` | `STOP` while nothing goes on | `STOPPED` happens at once |
| `START-AGAIN` | a further start during a transfer | begins when the buffer is done; the last one counts |
| `START-STOP` | a start and a `STOP` | the start begins after the STOP condition |
| `SUSPEND-WAIT` | `SUSPEND` while the master waits | `SUSPENDED` happens at once |
| `STOP-SUSPENDED` | `STOP` while the master is suspended | nothing, not even after `RESUME` |
| `RESUME-OTHER` | `RESUME` while the master is not suspended | takes back a `SUSPEND` that has had no effect yet |
| `STOP-SUSPEND` | a `STOP` and a `SUSPEND` for the end of the same byte | the `STOP` counts |
| `ERROR-REST` | the bytes behind one that was refused | are not sent: the master waits |
| `ERROR-START` | a start that waits when a byte is refused | begins all the same |
| `ERRORS-CLEAR` | bit 0 of `ERRORSRC` | is cleared as the others are |
| `OVERRUN` | a byte that comes too early for the memory | there is none |
| `AMOUNT-WHEN` | `AMOUNT` during a transfer | has the number of the last one until the last byte has been answered |
| `EMPTY` | a buffer of no bytes | only the address is sent; no byte is the last one, and the master waits |
| `LIST` | the place of the next buffer | right behind the last one |
| `LIST-WHEN` | the change of `PTR` in a list | with the START condition, by `MAXCNT` |
| `LIST-OTHER` | 2 to 7 in `LIST` | are like 0 |
| `FETCH-WHEN` | the time at which a byte is read from the memory | when its first bit goes on the line |
| `STORE-WHEN` | the time at which a byte is in the memory | when its last bit has been read |
| `OUTSIDE` | a buffer outside the data RAM | a byte that goes there is lost, one from there is 0, and both are counted |
| `SAMPLE` | the time at which SDA is read | the end of the time in which SCL is 1 |
| `STRETCH-PULSE` | SCL after another device has held it back | is 1 for its whole half of a bit |
| `ARBITRATION` | SDA that is 0 where the master has sent a 1 | it does not look |

## State and scope

The model holds the registers, the place in the transfer, the byte on the lines, and the tasks that wait for its end ([`state.sexp`](state.sexp)). It works on
levels: it says which of the two lines it makes 0, and is told their levels. What buffers in the memory have in common is in `crates/semulith-board/src/nrf52_dma.rs`.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 76 rules: 29 the product specification states, 47 that a board has to answer |
| `contract-obligations.sexp` | the same 76 as promises, each with a positive and a negative check in `crates/semulith-board/src/nrf52833_twim/checks.rs` |
| `expectations/` | 31 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
