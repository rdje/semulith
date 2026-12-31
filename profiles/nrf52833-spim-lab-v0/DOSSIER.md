# DOSSIER — `nrf52833-spim-lab-v0` (EXPERIMENTAL)

An **SPI master** (SPIM) of Nordic's nRF52833, the chip of the micro:bit V2, which has four. Opened by `MCU-NRF52833.2` (`2026-12-31`,
[`docs/tasks/MCU-NRF52833.md`](../../docs/tasks/MCU-NRF52833.md)): displays, cards for
files and many sensors are reached with it, and MicroPython has it as `spi`.

## The block

The masters have 4 KiB each, from `0x4000_3000`, `0x4000_4000`, `0x4002_3000` and `0x4002_F000` on. The first two share their places with the
two-wire masters. The fourth can do more than the others.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x010` | `start` | begins a transaction |
| `0x014` | `stop` | ends it after this byte |
| `0x01c` | `suspend` | holds it back after this byte |
| `0x020` | `resume` | lets it go on |
| `0x104` | `stopped` | the master has stopped |
| `0x110` | `endrx` | the buffer for what comes in is full |
| `0x118` | `end` | the transaction is over |
| `0x120` | `endtx` | the buffer for what goes out is empty |
| `0x14c` | `started` | a transaction begins |
| `0x200` | `shorts` | whether the next transaction follows |
| `0x304` | `intenset` | a 1 lets an event interrupt |
| `0x308` | `intenclr` | a 1 ends that |
| `0x400` | `stallstat` | whether the memory was too slow |
| `0x500` | `enable` | 7 turns the master on |
| `0x508` | `pselsck` | the pin for SCK |
| `0x50c` | `pselmosi` | the pin for MOSI |
| `0x510` | `pselmiso` | the pin for MISO |
| `0x514` | `pselcsn` | the pin for CSN |
| `0x524` | `frequency` | the speed |
| `0x534` | `rxdptr` | the address of the buffer for what comes in |
| `0x538` | `rxdmaxcnt` | its size |
| `0x53c` | `rxdamount` | the bytes in the last one |
| `0x540` | `rxdlist` | buffers one behind the other |
| `0x544` | `txdptr` | the address of the buffer for what goes out |
| `0x548` | `txdmaxcnt` | its size |
| `0x54c` | `txdamount` | the bytes of the last one |
| `0x550` | `txdlist` | buffers one behind the other |
| `0x554` | `config` | the order of the bits, phase and polarity of SCK |
| `0x560` | `rxdelay` | the time from an edge until MISO is read |
| `0x564` | `csndur` | the time between CSN and SCK |
| `0x568` | `csnpol` | 1 makes CSN active high |
| `0x56c` | `pseldcx` | the pin for DCX |
| `0x570` | `dcxcnt` | how many bytes are commands |
| `0x5c0` | `orc` | the byte for what is missing |

The expected reads in `expectations/` were derived from the product specification by hand, before a program ran. The model is `crates/semulith-board/src/nrf52833_spim.rs`, and the rules that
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
| `LESS-REGISTERS` | the registers for what a master cannot do | keep what is written, and do nothing |
| `SWITCH-OTHER` | another value than 0 and 7 in `ENABLE` | the master is off |
| `SWITCH-TASKS` | a task while the master is off | nothing |
| `SWITCH-BUSY` | a master that is turned off during a transaction | lets its pins go at once, without an event |
| `PINS-WHEN` | another pin while the master is on | counts at once |
| `INPUT-NONE` | MISO without a pin | every bit is 0 |
| `STARTED-WHEN` | `STARTED` | happens with the start |
| `START-TIME` | the time from the start to the first bit | 64 cycles of 64 MHz, or `CSNDUR` if that is more |
| `RATE-OTHER` | a speed that is not in the table | 2^33 divided by `FREQUENCY`, rounded down, is half a bit in cycles of 64 MHz, as for the seven rates up to 8 Mbps, and it is never less than 4 |
| `CHANGE` | another speed or mode during a transaction | the speed counts from the next half of a bit on, and the mode at once |
| `GAP` | the time between two bytes | none |
| `MOSI-REST` | MOSI while no byte is on its way | 0 |
| `END-WHEN` | the moment of `ENDTX` and `ENDRX` | the end of the last bit |
| `AMOUNT-WHEN` | `AMOUNT` during a transaction | has the number of the last one until the end of its buffer |
| `EMPTY` | a buffer of no bytes | is done when the first bit would begin |
| `STOP-END` | `END` after a `STOP` | happens too, before `STOPPED` |
| `STOP-IDLE` | `STOP` without a transaction | `STOPPED` happens at once |
| `STOP-START` | `STOP` and `START` | a `STOP` takes back a start that waits; a start after it begins when the master has stopped |
| `STOP-SHORTCUT` | the shortcut when the master is stopped | begins nothing |
| `START-AGAIN` | `START` during a transaction | begins the next one after it; several are like one |
| `RESUME-OTHER` | `RESUME` to a master that is not suspended | takes back a `SUSPEND` that has had no effect yet |
| `SUSPEND-LAST` | `SUSPEND` during the last byte | nothing |
| `SUSPEND-IDLE` | `SUSPEND` without a transaction | nothing |
| `STOP-SUSPENDED` | `STOP` while the transaction is suspended | ends it |
| `CSNDUR-EXACT` | the times around CSN | `CSNDUR` cycles after the last bit, and as long at rest; the first bit comes with the end of the start |
| `DCX-REST` | DCX while no byte is on its way | 1 |
| `COMMAND-WHEN` | another `DCXCNT` during a transaction | counts for the next byte |
| `STALL` | a memory that is too slow | never: `STALLSTAT` keeps what a program writes |
| `LIST` | the place of the next buffer | right behind the last one |
| `LIST-WHEN` | the change of `PTR` in a list | with the start, by `MAXCNT` |
| `LIST-OTHER` | 2 and 3 in `LIST` | are like 0 |
| `FETCH-WHEN` | the time at which a byte is read from the memory | when its first bit begins |
| `STORE-WHEN` | the time at which a byte is in the memory | when its last bit has been read |
| `OUTSIDE` | a buffer outside the data RAM | a byte that goes there is lost, one from there is 0, and both are counted |

## State and scope

The model holds the registers, two buffers, a byte in each direction, and the tasks that wait ([`state.sexp`](state.sexp)). The chip gives it the
memory and the level of its input, and takes the levels of its pins.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 79 rules: 38 the product specification states, 41 that a board has to answer |
| `contract-obligations.sexp` | the same 79 as promises, each with a positive and a negative check in `crates/semulith-board/src/nrf52833_spim/checks.rs` |
| `expectations/` | 27 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
