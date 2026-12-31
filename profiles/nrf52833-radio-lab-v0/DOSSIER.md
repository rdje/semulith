# DOSSIER — `nrf52833-radio-lab-v0` (EXPERIMENTAL)

The **radio** (RADIO) of Nordic's nRF52833, the chip of the micro:bit V2. Opened by `MCU-NRF52833.2` (`2026-12-31`,
[`docs/tasks/MCU-NRF52833.md`](../../docs/tasks/MCU-NRF52833.md)): two boards talk
to each other with it, and MicroPython has it as `radio`.

## The block

The radio has the 4 KiB from `0x4000_1000` on, and interrupt 1.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `txen` | turns the transmitter on |
| `0x004` | `rxen` | turns the receiver on |
| `0x008` | `start` | begins a packet, or the search for one |
| `0x00c` | `stop` | ends it |
| `0x010` | `disable` | turns the radio off |
| `0x014` | `rssistart` | measures how strong the signal is |
| `0x018` | `rssistop` | ends that |
| `0x01c` | `bcstart` | starts the counter of bits |
| `0x020` | `bcstop` | stops it |
| `0x024` | `edstart` | for IEEE 802.15.4, without a model |
| `0x028` | `edstop` | for IEEE 802.15.4, without a model |
| `0x02c` | `ccastart` | for IEEE 802.15.4, without a model |
| `0x030` | `ccastop` | for IEEE 802.15.4, without a model |
| `0x100` | `ready` | the radio is ready for a packet |
| `0x104` | `address` | the address is over |
| `0x108` | `payload` | the payload is over |
| `0x10c` | `end` | the packet is over |
| `0x110` | `disabled` | the radio is off |
| `0x114` | `devmatch` | the packet came from a device in the list |
| `0x118` | `devmiss` | it came from another one |
| `0x11c` | `rssiend` | a sample is there |
| `0x128` | `bcmatch` | so many bits have been counted |
| `0x130` | `crcok` | the packet that came is right |
| `0x134` | `crcerror` | it is wrong |
| `0x138` | `framestart` | for IEEE 802.15.4, without a model |
| `0x13c` | `edend` | for IEEE 802.15.4, without a model |
| `0x140` | `edstopped` | for IEEE 802.15.4, without a model |
| `0x144` | `ccaidle` | for IEEE 802.15.4, without a model |
| `0x148` | `ccabusy` | for IEEE 802.15.4, without a model |
| `0x14c` | `ccastopped` | for IEEE 802.15.4, without a model |
| `0x150` | `rateboost` | for the long range, without a model |
| `0x154` | `txready` | the transmitter is ready |
| `0x158` | `rxready` | the receiver is ready |
| `0x15c` | `mhrmatch` | for IEEE 802.15.4, without a model |
| `0x168` | `sync` | for the long range and IEEE 802.15.4, without a model |
| `0x16c` | `phyend` | the last bit is over |
| `0x170` | `ctepresent` | for direction finding, without a model |
| `0x200` | `shorts` | which events start which tasks |
| `0x304` | `intenset` | a 1 lets an event interrupt |
| `0x308` | `intenclr` | a 1 ends that |
| `0x400` | `crcstatus` | whether the last packet that came was right |
| `0x408` | `rxmatch` | the number of its address |
| `0x40c` | `rxcrc` | its CRC |
| `0x410` | `dai` | the number of the device from which it came |
| `0x414` | `pdustat` | whether its payload was too long |
| `0x44c` | `ctestatus` | for direction finding, without a model |
| `0x458` | `dfestatus` | for direction finding, without a model |
| `0x548` | `rssisample` | how strong the signal was |
| `0x550` | `state` | what the radio does |
| `0x668` | `edsample` | for IEEE 802.15.4, without a model |
| `0x958` | `dfepacketamount` | for direction finding, without a model |
| `0x504` | `packetptr` | where the packet is in the memory |
| `0x508` | `frequency` | the frequency |
| `0x50c` | `txpower` | the strength of the transmitter |
| `0x510` | `mode` | the speed, and how a bit becomes a signal |
| `0x514` | `pcnf0` | the sizes of preamble, S0, LENGTH and S1 |
| `0x518` | `pcnf1` | the sizes of payload and address, the order of the bits, and whitening |
| `0x51c` | `base0` | the base of address 0 |
| `0x520` | `base1` | the base of the others |
| `0x524` | `prefix0` | the prefixes of addresses 0 to 3 |
| `0x528` | `prefix1` | those of 4 to 7 |
| `0x52c` | `txaddress` | to which address a packet goes |
| `0x530` | `rxaddresses` | a bit for each address that is received |
| `0x534` | `crccnf` | the size of the CRC, and where it begins |
| `0x538` | `crcpoly` | its polynomial |
| `0x53c` | `crcinit` | what it begins with |
| `0x544` | `tifs` | the time between two packets |
| `0x554` | `datawhiteiv` | where the whitening begins |
| `0x560` | `bcc` | how many bits are counted |
| `0x600` to `0x61c` | `dab0…7` | the first 32 bits of the address of device n |
| `0x620` to `0x63c` | `dap0…7` | its other 16 bits |
| `0x640` | `dacnf` | which devices are in the list |
| `0x644` | `mhrmatchconf` | for IEEE 802.15.4, without a model |
| `0x648` | `mhrmatchmas` | for IEEE 802.15.4, without a model |
| `0x650` | `modecnf0` | the time of the ramp-up, and what goes out between packets |
| `0x660` | `sfd` | for IEEE 802.15.4, without a model |
| `0x664` | `edcnt` | for IEEE 802.15.4, without a model |
| `0x66c` | `ccactrl` | for IEEE 802.15.4, without a model |
| `0x900` | `dfemode` | for direction finding, without a model |
| `0x904` | `cteinlineconf` | for direction finding, without a model |
| `0x910` | `dfectrl1` | for direction finding, without a model |
| `0x914` | `dfectrl2` | for direction finding, without a model |
| `0x928` | `switchpattern` | for direction finding, without a model |
| `0x92c` | `clearpattern` | for direction finding, without a model |
| `0x930` to `0x94c` | `pseldfegpio0…7` | for direction finding, without a model |
| `0x950` | `dfepacketptr` | for direction finding, without a model |
| `0x954` | `dfepacketmaxcnt` | for direction finding, without a model |
| `0xffc` | `power` | 1 while the radio has power |

The expected reads in `expectations/` were derived from the product specification by hand, before a program ran. The model is `crates/semulith-board/src/nrf52833_radio.rs`, and the rules that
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
| `POWER-OFF` | a task while `POWER` is 0 | nothing |
| `FIRST-BIT` | the time from `START` to the first bit | none |
| `STATE-OTHER` | a task in another state than those in the figure | nothing |
| `STOP-WHEN` | a packet that is stopped | ends at once, without an event |
| `DISABLE-IDLE` | `DISABLE` while the radio is off | `DISABLED` happens at once |
| `RAMP-SENDS` | the signal of a transmitter that ramps up | none |
| `FREQUENCY-OTHER` | a value above 100 in `FREQUENCY` | goes on in steps of 1 MHz |
| `FREQUENCY-WHEN` | another `FREQUENCY` or `TXPOWER` | counts from the next ramp-up on |
| `TXPOWER-OTHER` | a strength that is not in the table | is the number of dBm that it says |
| `MODE-OTHER` | a mode that is not in the table | a start in it does nothing, and is counted. So do those for the long range and for IEEE 802.15.4, which have no model |
| `MODE-PAIR` | a signal in another mode | is not heard, but measured |
| `PREAMBLE-OTHER` | 2 or 3 in `PLEN` | 8 bits |
| `PREAMBLE-RECEIVED` | a wrong preamble | does not matter |
| `BALEN-OTHER` | another size of the base than 2, 3 or 4 | less is like 2, and more like 4 |
| `SEVERAL-ADDRESSES` | several addresses that match | the lowest number |
| `S1-EMPTY` | the byte of an `S1` that has no bits | keeps what it had |
| `FIELDS-LONG` | the two bytes of a long field | the low one is the first |
| `CRC-SHORT` | a `LENGTH` that is smaller than the CRC in it | no byte |
| `CRC-SKIP-OTHER` | 3 in `SKIPADDR` | is like 1 |
| `CRC-NONE` | a packet without a CRC | `CRCOK` happens |
| `CONFIG-WHEN` | another value in the registers for a packet | counts from the next start on |
| `LOST` | a signal that ends within a packet | every bit that is missing is a 0 |
| `TIFS-SHORT` | a `TIFS` that is too short | the next packet comes as soon as it can |
| `RSSI-SETTLE` | a sample right after a change of the signal | is that of the new one |
| `RSSI-OTHER` | a sample without a signal, or while the radio does not receive | 127, the weakest one |
| `COUNTER-EARLY` | `BCSTART` before the address is over | the counter begins there |
| `DEVICE-WHEN` | the time of `DEVMATCH` and `DEVMISS` | with the 48th bit of the payload |
| `DEVICE-NONE` | an empty list of devices | neither of the two events |
| `DEVICE-SHORT` | a payload of fewer than 6 bytes | neither of them |
| `DEVICE-ENDIAN` | the comparison with 1 in `ENDIAN` | neither of them |
| `FETCH-WHEN` | the time at which a byte is read from the memory | when its first bit begins |
| `STORE-WHEN` | the time at which a byte is in the memory | when its last bit is over |
| `OUTSIDE` | a packet outside the data RAM | a byte that goes there is lost, one from there is 0, and both are counted |

## State and scope

The model holds the registers, one of nine states, and the packet on its way, bit for bit ([`state.sexp`](state.sexp)). The chip gives it the
memory. What it sends in each cycle, and what arrives, goes through the board.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 107 rules: 67 the product specification states, 40 that a board has to answer |
| `contract-obligations.sexp` | the same 107 as promises, each with a positive and a negative check in `crates/semulith-board/src/nrf52833_radio/checks.rs` |
| `expectations/` | 29 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
