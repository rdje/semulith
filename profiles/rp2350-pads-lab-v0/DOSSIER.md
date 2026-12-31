# DOSSIER — `rp2350-pads-lab-v0` (EXPERIMENTAL)

The **pads** of Raspberry Pi's RP2350, in the revisions A3 and A4 of the chip. Opened by `MCU-RP2350.2` (`2026-12-31`,
[`docs/tasks/MCU-RP2350.md`](../../docs/tasks/MCU-RP2350.md)): each pin
ends in a pad, which drives the wire outside or listens to it. A program sets how: whether a button at the pin needs a resistor, for one.

## The block

Offsets from the block's base, which the chip puts at `0x4003_8000`, and `0x4004_0000` for the pads of the flash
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
| `0x07c` | `gpio30` | the pad of the pin 30 |
| `0x080` | `gpio31` | the pad of the pin 31 |
| `0x084` | `gpio32` | the pad of the pin 32 |
| `0x088` | `gpio33` | the pad of the pin 33 |
| `0x08c` | `gpio34` | the pad of the pin 34 |
| `0x090` | `gpio35` | the pad of the pin 35 |
| `0x094` | `gpio36` | the pad of the pin 36 |
| `0x098` | `gpio37` | the pad of the pin 37 |
| `0x09c` | `gpio38` | the pad of the pin 38 |
| `0x0a0` | `gpio39` | the pad of the pin 39 |
| `0x0a4` | `gpio40` | the pad of the pin 40 |
| `0x0a8` | `gpio41` | the pad of the pin 41 |
| `0x0ac` | `gpio42` | the pad of the pin 42 |
| `0x0b0` | `gpio43` | the pad of the pin 43 |
| `0x0b4` | `gpio44` | the pad of the pin 44 |
| `0x0b8` | `gpio45` | the pad of the pin 45 |
| `0x0bc` | `gpio46` | the pad of the pin 46 |
| `0x0c0` | `gpio47` | the pad of the pin 47 |
| `0x0c4` | `swclk` | the pad of the clock of the debug port |
| `0x0c8` | `swd` | the pad of its data |
| `0x8000` | `qspi_voltage_select` | the voltage of the inputs for the flash memory |
| `0x8004` | `qspi_gpio_qspi_sclk` | the pad SCLK |
| `0x8008` | `qspi_gpio_qspi_sd0` | the pad SD0 |
| `0x800c` | `qspi_gpio_qspi_sd1` | the pad SD1 |
| `0x8010` | `qspi_gpio_qspi_sd2` | the pad SD2 |
| `0x8014` | `qspi_gpio_qspi_sd3` | the pad SD3 |
| `0x8018` | `qspi_gpio_qspi_ss` | the pad SS |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/rp2350_pads.rs`, and the rules that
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
| `INPUT-OFF` | what the chip sees where an input is off | a low level |
| `FLOATING` | a pad that nothing drives and nothing pulls | is low, and the model tells that it floats |
| `CONFLICT` | a pad that both sides drive to different levels | has that of the outside part, and the model tells it |
| `ISO-RACE` | settings that are written together with a 1 for `ISO` | do not reach the pad until `ISO` is cleared |

## State and scope

The model holds the register of each pad, what its latch holds, and its level ([`state.sexp`](state.sexp)). It is told what the function of the pin
does and what is connected outside, and it says which level the pad has and what the chip sees. It also tells when a pad floats, and when two parts
drive one.

## Beside the RP2040

| What | RP2040 | RP2350 |
| --- | --- | --- |
| a pin after a power-up | its input is on | its input is off, and its pad is isolated |
| `ISO`, bit 8 | not there | set after a power-up: a program clears it before the pin does anything |
| the pins of the board | 30 | 48, of which the small package brings out 30 |
| `SWCLK` and `SWD` | at `0x7C` and `0x80` | at `0xC4` and `0xC8` |

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 30 rules: 22 the data sheet states, 8 that a board has to answer |
| `contract-obligations.sexp` | the same 30 as promises, each with a positive and a negative check in `crates/semulith-board/src/rp2350_pads/checks.rs` |
| `expectations/` | 20 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
