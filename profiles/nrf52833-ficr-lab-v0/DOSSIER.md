# DOSSIER — `nrf52833-ficr-lab-v0` (EXPERIMENTAL)

The **factory registers** (FICR) of Nordic's nRF52833, the chip of the micro:bit V2. Opened by `MCU-NRF52833.2` (`2026-12-30`,
[`docs/tasks/MCU-NRF52833.md`](../../docs/tasks/MCU-NRF52833.md)): a program
learns which chip it runs on, how much memory that has, and which number no other chip has.

## The block

They stand at `0x1000_0000`, in front of the settings of the user.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x010` | `codepagesize` | the bytes of a page of the flash |
| `0x014` | `codesize` | the number of pages |
| `0x060` to `0x064` | `deviceid0…1` | the number of this chip |
| `0x080` to `0x08c` | `er0…3` | the encryption root |
| `0x090` to `0x09c` | `ir0…3` | the identity root |
| `0x0a0` | `deviceaddrtype` | whether the address is a random one |
| `0x0a4` to `0x0a8` | `deviceaddr0…1` | the address for the radio |
| `0x100` | `part` | the name of the chip |
| `0x104` | `variant` | its version |
| `0x108` | `package` | its package |
| `0x10c` | `ram` | the kilobytes of RAM |
| `0x110` | `flash` | the kilobytes of flash |
| `0x350` to `0x358` | `prodtest0…2` | whether the maker has tested it |
| `0x404` to `0x418` | `a0…5` | slopes for the temperature sensor |
| `0x41c` to `0x430` | `b0…5` | intercepts for it |
| `0x434` to `0x444` | `t0…4` | the ends of its segments |
| `0x450` to `0x45c` | `tagheader0…3` | the name of an NFC tag |

The expected reads in `expectations/` were derived from the product specification by hand, before a program ran. The model is `crates/semulith-board/src/nrf52833_ficr.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/nrf52_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `ACCESS-OTHER` | a misaligned access, or not one of 32 bits | refused |
| `RESERVED` | an offset that the overview does not name | reads 0, ignores the write, and counts it |
| `VALUES` | what is written into a chip | the one who builds it gives it |
| `ADDRESS-TYPE-REST` | the other bits of `DEVICEADDRTYPE` | 1, as in flash that is not written |
| `ADDRESS-REST` | the upper half of the second word of `DEVICEADDR` | 1 in every bit, for the same reason |
| `CORRECTION-USE` | the values for the temperature sensor | a program has to bring them there |

## State and scope

The model holds what the maker has written, by its meaning ([`state.sexp`](state.sexp)): an identifier, two roots, an address, a version and a
package, the correction of the temperature sensor and the name of a tag. The one who builds the chip gives them.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 21 rules: 15 the product specification states, 6 that a board has to answer |
| `contract-obligations.sexp` | the same 21 as promises, each with a positive and a negative check in `crates/semulith-board/src/nrf52833_ficr/checks.rs` |
| `expectations/` | 3 steps in 1 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
