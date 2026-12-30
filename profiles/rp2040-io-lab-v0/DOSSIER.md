# DOSSIER — `rp2040-io-lab-v0` (EXPERIMENTAL)

The **functions of the pins** of Raspberry Pi's RP2040. Opened by `MCU-RP2040.2` (`2026-12-30`,
[`docs/tasks/MCU-RP2040.md`](../../docs/tasks/MCU-RP2040.md)): a program
gives each pin to a device with it: a serial port, a light that it switches itself, or the flash memory. It also lets a pin interrupt.

## The block

Offsets from the block's base, which the chip puts at `0x4001_4000`, and `0x4001_8000` for the pins of the flash
memory. Each register is there three times more, at `+ 0x1000`, `+ 0x2000` and
`+ 0x3000`, where a write toggles, sets and clears single bits.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `gpio0_status` | the state of the pin 0 |
| `0x004` | `gpio0_ctrl` | its function, and its changes |
| `0x008` | `gpio1_status` | the state of the pin 1 |
| `0x00c` | `gpio1_ctrl` | its function, and its changes |
| `0x010` | `gpio2_status` | the state of the pin 2 |
| `0x014` | `gpio2_ctrl` | its function, and its changes |
| `0x018` | `gpio3_status` | the state of the pin 3 |
| `0x01c` | `gpio3_ctrl` | its function, and its changes |
| `0x020` | `gpio4_status` | the state of the pin 4 |
| `0x024` | `gpio4_ctrl` | its function, and its changes |
| `0x028` | `gpio5_status` | the state of the pin 5 |
| `0x02c` | `gpio5_ctrl` | its function, and its changes |
| `0x030` | `gpio6_status` | the state of the pin 6 |
| `0x034` | `gpio6_ctrl` | its function, and its changes |
| `0x038` | `gpio7_status` | the state of the pin 7 |
| `0x03c` | `gpio7_ctrl` | its function, and its changes |
| `0x040` | `gpio8_status` | the state of the pin 8 |
| `0x044` | `gpio8_ctrl` | its function, and its changes |
| `0x048` | `gpio9_status` | the state of the pin 9 |
| `0x04c` | `gpio9_ctrl` | its function, and its changes |
| `0x050` | `gpio10_status` | the state of the pin 10 |
| `0x054` | `gpio10_ctrl` | its function, and its changes |
| `0x058` | `gpio11_status` | the state of the pin 11 |
| `0x05c` | `gpio11_ctrl` | its function, and its changes |
| `0x060` | `gpio12_status` | the state of the pin 12 |
| `0x064` | `gpio12_ctrl` | its function, and its changes |
| `0x068` | `gpio13_status` | the state of the pin 13 |
| `0x06c` | `gpio13_ctrl` | its function, and its changes |
| `0x070` | `gpio14_status` | the state of the pin 14 |
| `0x074` | `gpio14_ctrl` | its function, and its changes |
| `0x078` | `gpio15_status` | the state of the pin 15 |
| `0x07c` | `gpio15_ctrl` | its function, and its changes |
| `0x080` | `gpio16_status` | the state of the pin 16 |
| `0x084` | `gpio16_ctrl` | its function, and its changes |
| `0x088` | `gpio17_status` | the state of the pin 17 |
| `0x08c` | `gpio17_ctrl` | its function, and its changes |
| `0x090` | `gpio18_status` | the state of the pin 18 |
| `0x094` | `gpio18_ctrl` | its function, and its changes |
| `0x098` | `gpio19_status` | the state of the pin 19 |
| `0x09c` | `gpio19_ctrl` | its function, and its changes |
| `0x0a0` | `gpio20_status` | the state of the pin 20 |
| `0x0a4` | `gpio20_ctrl` | its function, and its changes |
| `0x0a8` | `gpio21_status` | the state of the pin 21 |
| `0x0ac` | `gpio21_ctrl` | its function, and its changes |
| `0x0b0` | `gpio22_status` | the state of the pin 22 |
| `0x0b4` | `gpio22_ctrl` | its function, and its changes |
| `0x0b8` | `gpio23_status` | the state of the pin 23 |
| `0x0bc` | `gpio23_ctrl` | its function, and its changes |
| `0x0c0` | `gpio24_status` | the state of the pin 24 |
| `0x0c4` | `gpio24_ctrl` | its function, and its changes |
| `0x0c8` | `gpio25_status` | the state of the pin 25 |
| `0x0cc` | `gpio25_ctrl` | its function, and its changes |
| `0x0d0` | `gpio26_status` | the state of the pin 26 |
| `0x0d4` | `gpio26_ctrl` | its function, and its changes |
| `0x0d8` | `gpio27_status` | the state of the pin 27 |
| `0x0dc` | `gpio27_ctrl` | its function, and its changes |
| `0x0e0` | `gpio28_status` | the state of the pin 28 |
| `0x0e4` | `gpio28_ctrl` | its function, and its changes |
| `0x0e8` | `gpio29_status` | the state of the pin 29 |
| `0x0ec` | `gpio29_ctrl` | its function, and its changes |
| `0x0f0` | `intr0` | the raw interrupts of the pins 0 to 7 |
| `0x0f4` | `intr1` | the raw interrupts of the pins 8 to 15 |
| `0x0f8` | `intr2` | the raw interrupts of the pins 16 to 23 |
| `0x0fc` | `intr3` | the raw interrupts of the pins 24 to 29 |
| `0x100` | `proc0_inte0` | what is enabled for processor 0 of the pins 0 to 7 |
| `0x104` | `proc0_inte1` | what is enabled for processor 0 of the pins 8 to 15 |
| `0x108` | `proc0_inte2` | what is enabled for processor 0 of the pins 16 to 23 |
| `0x10c` | `proc0_inte3` | what is enabled for processor 0 of the pins 24 to 29 |
| `0x110` | `proc0_intf0` | what is forced for processor 0 of the pins 0 to 7 |
| `0x114` | `proc0_intf1` | what is forced for processor 0 of the pins 8 to 15 |
| `0x118` | `proc0_intf2` | what is forced for processor 0 of the pins 16 to 23 |
| `0x11c` | `proc0_intf3` | what is forced for processor 0 of the pins 24 to 29 |
| `0x120` | `proc0_ints0` | what is pending for processor 0 of the pins 0 to 7 |
| `0x124` | `proc0_ints1` | what is pending for processor 0 of the pins 8 to 15 |
| `0x128` | `proc0_ints2` | what is pending for processor 0 of the pins 16 to 23 |
| `0x12c` | `proc0_ints3` | what is pending for processor 0 of the pins 24 to 29 |
| `0x130` | `proc1_inte0` | what is enabled for processor 1 of the pins 0 to 7 |
| `0x134` | `proc1_inte1` | what is enabled for processor 1 of the pins 8 to 15 |
| `0x138` | `proc1_inte2` | what is enabled for processor 1 of the pins 16 to 23 |
| `0x13c` | `proc1_inte3` | what is enabled for processor 1 of the pins 24 to 29 |
| `0x140` | `proc1_intf0` | what is forced for processor 1 of the pins 0 to 7 |
| `0x144` | `proc1_intf1` | what is forced for processor 1 of the pins 8 to 15 |
| `0x148` | `proc1_intf2` | what is forced for processor 1 of the pins 16 to 23 |
| `0x14c` | `proc1_intf3` | what is forced for processor 1 of the pins 24 to 29 |
| `0x150` | `proc1_ints0` | what is pending for processor 1 of the pins 0 to 7 |
| `0x154` | `proc1_ints1` | what is pending for processor 1 of the pins 8 to 15 |
| `0x158` | `proc1_ints2` | what is pending for processor 1 of the pins 16 to 23 |
| `0x15c` | `proc1_ints3` | what is pending for processor 1 of the pins 24 to 29 |
| `0x160` | `dormant_wake_inte0` | what is enabled for the waking of the chip of the pins 0 to 7 |
| `0x164` | `dormant_wake_inte1` | what is enabled for the waking of the chip of the pins 8 to 15 |
| `0x168` | `dormant_wake_inte2` | what is enabled for the waking of the chip of the pins 16 to 23 |
| `0x16c` | `dormant_wake_inte3` | what is enabled for the waking of the chip of the pins 24 to 29 |
| `0x170` | `dormant_wake_intf0` | what is forced for the waking of the chip of the pins 0 to 7 |
| `0x174` | `dormant_wake_intf1` | what is forced for the waking of the chip of the pins 8 to 15 |
| `0x178` | `dormant_wake_intf2` | what is forced for the waking of the chip of the pins 16 to 23 |
| `0x17c` | `dormant_wake_intf3` | what is forced for the waking of the chip of the pins 24 to 29 |
| `0x180` | `dormant_wake_ints0` | what is pending for the waking of the chip of the pins 0 to 7 |
| `0x184` | `dormant_wake_ints1` | what is pending for the waking of the chip of the pins 8 to 15 |
| `0x188` | `dormant_wake_ints2` | what is pending for the waking of the chip of the pins 16 to 23 |
| `0x18c` | `dormant_wake_ints3` | what is pending for the waking of the chip of the pins 24 to 29 |
| `0x4000` | `gpio_qspi_sclk_status` | the state of the pin SCLK of the flash memory |
| `0x4004` | `gpio_qspi_sclk_ctrl` | its function, and its changes |
| `0x4008` | `gpio_qspi_ss_status` | the state of the pin SS of the flash memory |
| `0x400c` | `gpio_qspi_ss_ctrl` | its function, and its changes |
| `0x4010` | `gpio_qspi_sd0_status` | the state of the pin SD0 of the flash memory |
| `0x4014` | `gpio_qspi_sd0_ctrl` | its function, and its changes |
| `0x4018` | `gpio_qspi_sd1_status` | the state of the pin SD1 of the flash memory |
| `0x401c` | `gpio_qspi_sd1_ctrl` | its function, and its changes |
| `0x4020` | `gpio_qspi_sd2_status` | the state of the pin SD2 of the flash memory |
| `0x4024` | `gpio_qspi_sd2_ctrl` | its function, and its changes |
| `0x4028` | `gpio_qspi_sd3_status` | the state of the pin SD3 of the flash memory |
| `0x402c` | `gpio_qspi_sd3_ctrl` | its function, and its changes |
| `0x4030` | `intr` | the raw interrupts of these six |
| `0x4034` | `proc0_inte` | what is enabled for processor 0 of these six |
| `0x4038` | `proc0_intf` | what is forced for processor 0 of these six |
| `0x403c` | `proc0_ints` | what is pending for processor 0 of these six |
| `0x4040` | `proc1_inte` | what is enabled for processor 1 of these six |
| `0x4044` | `proc1_intf` | what is forced for processor 1 of these six |
| `0x4048` | `proc1_ints` | what is pending for processor 1 of these six |
| `0x404c` | `dormant_wake_inte` | what is enabled for the waking of the chip of these six |
| `0x4050` | `dormant_wake_intf` | what is forced for the waking of the chip of these six |
| `0x4054` | `dormant_wake_ints` | what is pending for the waking of the chip of these six |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/rp2040_io.rs`, and the rules that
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
| `FUNCTION-OTHER` | a number that the tables do not name for the pin | chooses nothing, like 31 |
| `INPUT-NONE` | an input of a device that no pin has | low |
| `FLAG-PLACE` | a write to `INTR` at one of the three other places | a 1 in the data clears an edge there too |
| `PULSE` | how long a level has to last | every change that the model is told is an edge |
| `OVERRIDE-EDGE` | a new `IRQOVER` that changes what the interrupts see | makes an edge |

## State and scope

The model holds the control of each pin and its edges ([`state.sexp`](state.sexp)). It is told what the devices do and which levels the pads
have, and it says what each pad gets, what each device sees, and whether a processor is interrupted.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 30 rules: 21 the data sheet states, 9 that a board has to answer |
| `contract-obligations.sexp` | the same 30 as promises, each with a positive and a negative check in `crates/semulith-board/src/rp2040_io/checks.rs` |
| `expectations/` | 49 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
