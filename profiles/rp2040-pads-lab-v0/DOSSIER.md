# DOSSIER — `rp2040-pads-lab-v0` (EXPERIMENTAL)

The **pads** of Raspberry Pi's RP2040. Opened by `MCU-RP2040.2` (`2026-12-30`,
[`docs/tasks/MCU-RP2040.md`](../../docs/tasks/MCU-RP2040.md)): each pin
ends in a pad, which drives the wire outside or listens to it. A program sets how: whether a button at the pin needs a resistor, for one.

## The block

Offsets from the block's base, which the chip puts at `0x4001_C000`, and `0x4002_0000` for the pads of the flash
memory. Each register is there three times more, at `+ 0x1000`, `+ 0x2000` and
`+ 0x3000`, where a write toggles, sets and clears single bits.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `voltage_select` | the voltage of the inputs |
| `0x004` | `gpio0` | the pad of the pin 0 |
| `0x008` | `gpio1` | the pad of the pin 1 |
| `0x00c` | `gpio2` | the pad of the pin 2 |
| `0x010` | `gpio3` | the pad of the pin 3 |
| `0x014` | `gpio4` | the pad of the pin 4 |
| `0x018` | `gpio5` | the pad of the pin 5 |
| `0x01c` | `gpio6` | the pad of the pin 6 |
| `0x020` | `gpio7` | the pad of the pin 7 |
| `0x024` | `gpio8` | the pad of the pin 8 |
| `0x028` | `gpio9` | the pad of the pin 9 |
| `0x02c` | `gpio10` | the pad of the pin 10 |
| `0x030` | `gpio11` | the pad of the pin 11 |
| `0x034` | `gpio12` | the pad of the pin 12 |
| `0x038` | `gpio13` | the pad of the pin 13 |
| `0x03c` | `gpio14` | the pad of the pin 14 |
| `0x040` | `gpio15` | the pad of the pin 15 |
| `0x044` | `gpio16` | the pad of the pin 16 |
| `0x048` | `gpio17` | the pad of the pin 17 |
| `0x04c` | `gpio18` | the pad of the pin 18 |
| `0x050` | `gpio19` | the pad of the pin 19 |
| `0x054` | `gpio20` | the pad of the pin 20 |
| `0x058` | `gpio21` | the pad of the pin 21 |
| `0x05c` | `gpio22` | the pad of the pin 22 |
| `0x060` | `gpio23` | the pad of the pin 23 |
| `0x064` | `gpio24` | the pad of the pin 24 |
| `0x068` | `gpio25` | the pad of the pin 25 |
| `0x06c` | `gpio26` | the pad of the pin 26 |
| `0x070` | `gpio27` | the pad of the pin 27 |
| `0x074` | `gpio28` | the pad of the pin 28 |
| `0x078` | `gpio29` | the pad of the pin 29 |
| `0x07c` | `swclk` | the pad of the clock of the debug port |
| `0x080` | `swd` | the pad of its data |
| `0x4000` | `qspi_voltage_select` | the voltage of the inputs for the flash memory |
| `0x4004` | `qspi_gpio_qspi_sclk` | the pad SCLK |
| `0x4008` | `qspi_gpio_qspi_sd0` | the pad SD0 |
| `0x400c` | `qspi_gpio_qspi_sd1` | the pad SD1 |
| `0x4010` | `qspi_gpio_qspi_sd2` | the pad SD2 |
| `0x4014` | `qspi_gpio_qspi_sd3` | the pad SD3 |
| `0x4018` | `qspi_gpio_qspi_ss` | the pad SS |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/rp2040_pads.rs`, and the rules that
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
| `INPUT-OFF` | what the chip sees where an input is off | a low level |
| `FLOATING` | a pad that nothing drives and nothing pulls | is low, and the model tells that it floats |
| `CONFLICT` | a pad that both sides drive to different levels | has that of the outside part, and the model tells it |

## State and scope

The model holds the register of each pad and its level ([`state.sexp`](state.sexp)). It is told what the function of the pin does and what is
connected outside, and it says which level the pad has and what the chip sees. It also tells when a pad floats, and when two parts drive one.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 23 rules: 16 the data sheet states, 7 that a board has to answer |
| `contract-obligations.sexp` | the same 23 as promises, each with a positive and a negative check in `crates/semulith-board/src/rp2040_pads/checks.rs` |
| `expectations/` | 11 steps in 2 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
