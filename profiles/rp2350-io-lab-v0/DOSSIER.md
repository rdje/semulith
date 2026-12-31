# DOSSIER — `rp2350-io-lab-v0` (EXPERIMENTAL)

The **functions of the pins** of Raspberry Pi's RP2350. Opened by `MCU-RP2350.2` (`2026-12-31`,
[`docs/tasks/MCU-RP2350.md`](../../docs/tasks/MCU-RP2350.md)): a program
gives each pin to a device with it: a serial port, a light that it switches itself, or the flash memory. It also lets a pin interrupt.

## The block

Offsets from the block's base, which the chip puts at `0x4002_8000`, and `0x4003_0000` for the pins of USB and of the flash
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
| `0x0f0` | `gpio30_status` | the state of the pin 30 |
| `0x0f4` | `gpio30_ctrl` | its function, and its changes |
| `0x0f8` | `gpio31_status` | the state of the pin 31 |
| `0x0fc` | `gpio31_ctrl` | its function, and its changes |
| `0x100` | `gpio32_status` | the state of the pin 32 |
| `0x104` | `gpio32_ctrl` | its function, and its changes |
| `0x108` | `gpio33_status` | the state of the pin 33 |
| `0x10c` | `gpio33_ctrl` | its function, and its changes |
| `0x110` | `gpio34_status` | the state of the pin 34 |
| `0x114` | `gpio34_ctrl` | its function, and its changes |
| `0x118` | `gpio35_status` | the state of the pin 35 |
| `0x11c` | `gpio35_ctrl` | its function, and its changes |
| `0x120` | `gpio36_status` | the state of the pin 36 |
| `0x124` | `gpio36_ctrl` | its function, and its changes |
| `0x128` | `gpio37_status` | the state of the pin 37 |
| `0x12c` | `gpio37_ctrl` | its function, and its changes |
| `0x130` | `gpio38_status` | the state of the pin 38 |
| `0x134` | `gpio38_ctrl` | its function, and its changes |
| `0x138` | `gpio39_status` | the state of the pin 39 |
| `0x13c` | `gpio39_ctrl` | its function, and its changes |
| `0x140` | `gpio40_status` | the state of the pin 40 |
| `0x144` | `gpio40_ctrl` | its function, and its changes |
| `0x148` | `gpio41_status` | the state of the pin 41 |
| `0x14c` | `gpio41_ctrl` | its function, and its changes |
| `0x150` | `gpio42_status` | the state of the pin 42 |
| `0x154` | `gpio42_ctrl` | its function, and its changes |
| `0x158` | `gpio43_status` | the state of the pin 43 |
| `0x15c` | `gpio43_ctrl` | its function, and its changes |
| `0x160` | `gpio44_status` | the state of the pin 44 |
| `0x164` | `gpio44_ctrl` | its function, and its changes |
| `0x168` | `gpio45_status` | the state of the pin 45 |
| `0x16c` | `gpio45_ctrl` | its function, and its changes |
| `0x170` | `gpio46_status` | the state of the pin 46 |
| `0x174` | `gpio46_ctrl` | its function, and its changes |
| `0x178` | `gpio47_status` | the state of the pin 47 |
| `0x17c` | `gpio47_ctrl` | its function, and its changes |
| `0x200` | `irqsummary_proc0_secure0` | which pin interrupts processor 0 of the pins 0 to 31, for the secure side |
| `0x204` | `irqsummary_proc0_secure1` | which pin interrupts processor 0 of the pins 32 to 47, for the secure side |
| `0x208` | `irqsummary_proc0_nonsecure0` | which pin interrupts processor 0 of the pins 0 to 31, for the other side |
| `0x20c` | `irqsummary_proc0_nonsecure1` | which pin interrupts processor 0 of the pins 32 to 47, for the other side |
| `0x210` | `irqsummary_proc1_secure0` | which pin interrupts processor 1 of the pins 0 to 31, for the secure side |
| `0x214` | `irqsummary_proc1_secure1` | which pin interrupts processor 1 of the pins 32 to 47, for the secure side |
| `0x218` | `irqsummary_proc1_nonsecure0` | which pin interrupts processor 1 of the pins 0 to 31, for the other side |
| `0x21c` | `irqsummary_proc1_nonsecure1` | which pin interrupts processor 1 of the pins 32 to 47, for the other side |
| `0x220` | `irqsummary_coma_wake_secure0` | which pin interrupts the waking of the chip of the pins 0 to 31, for the secure side |
| `0x224` | `irqsummary_coma_wake_secure1` | which pin interrupts the waking of the chip of the pins 32 to 47, for the secure side |
| `0x228` | `irqsummary_coma_wake_nonsecure0` | which pin interrupts the waking of the chip of the pins 0 to 31, for the other side |
| `0x22c` | `irqsummary_coma_wake_nonsecure1` | which pin interrupts the waking of the chip of the pins 32 to 47, for the other side |
| `0x230` | `intr0` | the raw interrupts of the pins 0 to 7 |
| `0x234` | `intr1` | the raw interrupts of the pins 8 to 15 |
| `0x238` | `intr2` | the raw interrupts of the pins 16 to 23 |
| `0x23c` | `intr3` | the raw interrupts of the pins 24 to 31 |
| `0x240` | `intr4` | the raw interrupts of the pins 32 to 39 |
| `0x244` | `intr5` | the raw interrupts of the pins 40 to 47 |
| `0x248` | `proc0_inte0` | what is enabled for processor 0 of the pins 0 to 7 |
| `0x24c` | `proc0_inte1` | what is enabled for processor 0 of the pins 8 to 15 |
| `0x250` | `proc0_inte2` | what is enabled for processor 0 of the pins 16 to 23 |
| `0x254` | `proc0_inte3` | what is enabled for processor 0 of the pins 24 to 31 |
| `0x258` | `proc0_inte4` | what is enabled for processor 0 of the pins 32 to 39 |
| `0x25c` | `proc0_inte5` | what is enabled for processor 0 of the pins 40 to 47 |
| `0x260` | `proc0_intf0` | what is forced for processor 0 of the pins 0 to 7 |
| `0x264` | `proc0_intf1` | what is forced for processor 0 of the pins 8 to 15 |
| `0x268` | `proc0_intf2` | what is forced for processor 0 of the pins 16 to 23 |
| `0x26c` | `proc0_intf3` | what is forced for processor 0 of the pins 24 to 31 |
| `0x270` | `proc0_intf4` | what is forced for processor 0 of the pins 32 to 39 |
| `0x274` | `proc0_intf5` | what is forced for processor 0 of the pins 40 to 47 |
| `0x278` | `proc0_ints0` | what is pending for processor 0 of the pins 0 to 7 |
| `0x27c` | `proc0_ints1` | what is pending for processor 0 of the pins 8 to 15 |
| `0x280` | `proc0_ints2` | what is pending for processor 0 of the pins 16 to 23 |
| `0x284` | `proc0_ints3` | what is pending for processor 0 of the pins 24 to 31 |
| `0x288` | `proc0_ints4` | what is pending for processor 0 of the pins 32 to 39 |
| `0x28c` | `proc0_ints5` | what is pending for processor 0 of the pins 40 to 47 |
| `0x290` | `proc1_inte0` | what is enabled for processor 1 of the pins 0 to 7 |
| `0x294` | `proc1_inte1` | what is enabled for processor 1 of the pins 8 to 15 |
| `0x298` | `proc1_inte2` | what is enabled for processor 1 of the pins 16 to 23 |
| `0x29c` | `proc1_inte3` | what is enabled for processor 1 of the pins 24 to 31 |
| `0x2a0` | `proc1_inte4` | what is enabled for processor 1 of the pins 32 to 39 |
| `0x2a4` | `proc1_inte5` | what is enabled for processor 1 of the pins 40 to 47 |
| `0x2a8` | `proc1_intf0` | what is forced for processor 1 of the pins 0 to 7 |
| `0x2ac` | `proc1_intf1` | what is forced for processor 1 of the pins 8 to 15 |
| `0x2b0` | `proc1_intf2` | what is forced for processor 1 of the pins 16 to 23 |
| `0x2b4` | `proc1_intf3` | what is forced for processor 1 of the pins 24 to 31 |
| `0x2b8` | `proc1_intf4` | what is forced for processor 1 of the pins 32 to 39 |
| `0x2bc` | `proc1_intf5` | what is forced for processor 1 of the pins 40 to 47 |
| `0x2c0` | `proc1_ints0` | what is pending for processor 1 of the pins 0 to 7 |
| `0x2c4` | `proc1_ints1` | what is pending for processor 1 of the pins 8 to 15 |
| `0x2c8` | `proc1_ints2` | what is pending for processor 1 of the pins 16 to 23 |
| `0x2cc` | `proc1_ints3` | what is pending for processor 1 of the pins 24 to 31 |
| `0x2d0` | `proc1_ints4` | what is pending for processor 1 of the pins 32 to 39 |
| `0x2d4` | `proc1_ints5` | what is pending for processor 1 of the pins 40 to 47 |
| `0x2d8` | `dormant_wake_inte0` | what is enabled for the waking of the chip of the pins 0 to 7 |
| `0x2dc` | `dormant_wake_inte1` | what is enabled for the waking of the chip of the pins 8 to 15 |
| `0x2e0` | `dormant_wake_inte2` | what is enabled for the waking of the chip of the pins 16 to 23 |
| `0x2e4` | `dormant_wake_inte3` | what is enabled for the waking of the chip of the pins 24 to 31 |
| `0x2e8` | `dormant_wake_inte4` | what is enabled for the waking of the chip of the pins 32 to 39 |
| `0x2ec` | `dormant_wake_inte5` | what is enabled for the waking of the chip of the pins 40 to 47 |
| `0x2f0` | `dormant_wake_intf0` | what is forced for the waking of the chip of the pins 0 to 7 |
| `0x2f4` | `dormant_wake_intf1` | what is forced for the waking of the chip of the pins 8 to 15 |
| `0x2f8` | `dormant_wake_intf2` | what is forced for the waking of the chip of the pins 16 to 23 |
| `0x2fc` | `dormant_wake_intf3` | what is forced for the waking of the chip of the pins 24 to 31 |
| `0x300` | `dormant_wake_intf4` | what is forced for the waking of the chip of the pins 32 to 39 |
| `0x304` | `dormant_wake_intf5` | what is forced for the waking of the chip of the pins 40 to 47 |
| `0x308` | `dormant_wake_ints0` | what is pending for the waking of the chip of the pins 0 to 7 |
| `0x30c` | `dormant_wake_ints1` | what is pending for the waking of the chip of the pins 8 to 15 |
| `0x310` | `dormant_wake_ints2` | what is pending for the waking of the chip of the pins 16 to 23 |
| `0x314` | `dormant_wake_ints3` | what is pending for the waking of the chip of the pins 24 to 31 |
| `0x318` | `dormant_wake_ints4` | what is pending for the waking of the chip of the pins 32 to 39 |
| `0x31c` | `dormant_wake_ints5` | what is pending for the waking of the chip of the pins 40 to 47 |
| `0x8000` | `usbphy_dp_status` | the state of the pin DP of USB |
| `0x8004` | `usbphy_dp_ctrl` | its function, and its changes |
| `0x8008` | `usbphy_dm_status` | the state of the pin DM of USB |
| `0x800c` | `usbphy_dm_ctrl` | its function, and its changes |
| `0x8010` | `gpio_qspi_sclk_status` | the state of the pin SCLK of the flash memory |
| `0x8014` | `gpio_qspi_sclk_ctrl` | its function, and its changes |
| `0x8018` | `gpio_qspi_ss_status` | the state of the pin SS of the flash memory |
| `0x801c` | `gpio_qspi_ss_ctrl` | its function, and its changes |
| `0x8020` | `gpio_qspi_sd0_status` | the state of the pin SD0 of the flash memory |
| `0x8024` | `gpio_qspi_sd0_ctrl` | its function, and its changes |
| `0x8028` | `gpio_qspi_sd1_status` | the state of the pin SD1 of the flash memory |
| `0x802c` | `gpio_qspi_sd1_ctrl` | its function, and its changes |
| `0x8030` | `gpio_qspi_sd2_status` | the state of the pin SD2 of the flash memory |
| `0x8034` | `gpio_qspi_sd2_ctrl` | its function, and its changes |
| `0x8038` | `gpio_qspi_sd3_status` | the state of the pin SD3 of the flash memory |
| `0x803c` | `gpio_qspi_sd3_ctrl` | its function, and its changes |
| `0x8200` | `irqsummary_proc0_secure` | which pin interrupts processor 0, for the secure side |
| `0x8204` | `irqsummary_proc0_nonsecure` | which pin interrupts processor 0, for the other side |
| `0x8208` | `irqsummary_proc1_secure` | which pin interrupts processor 1, for the secure side |
| `0x820c` | `irqsummary_proc1_nonsecure` | which pin interrupts processor 1, for the other side |
| `0x8210` | `irqsummary_coma_wake_secure` | which pin interrupts the waking of the chip, for the secure side |
| `0x8214` | `irqsummary_coma_wake_nonsecure` | which pin interrupts the waking of the chip, for the other side |
| `0x8218` | `intr` | the raw interrupts of these eight |
| `0x821c` | `proc0_inte` | what is enabled for processor 0 of these eight |
| `0x8220` | `proc0_intf` | what is forced for processor 0 of these eight |
| `0x8224` | `proc0_ints` | what is pending for processor 0 of these eight |
| `0x8228` | `proc1_inte` | what is enabled for processor 1 of these eight |
| `0x822c` | `proc1_intf` | what is forced for processor 1 of these eight |
| `0x8230` | `proc1_ints` | what is pending for processor 1 of these eight |
| `0x8234` | `dormant_wake_inte` | what is enabled for the waking of the chip of these eight |
| `0x8238` | `dormant_wake_intf` | what is forced for the waking of the chip of these eight |
| `0x823c` | `dormant_wake_ints` | what is pending for the waking of the chip of these eight |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/rp2350_io.rs`, and the rules that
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
| `FUNCTION-OTHER` | a number that the tables do not name for the pin | chooses nothing, like 31 |
| `INPUT-NONE` | an input of a device that no pin has | low |
| `FLAG-PLACE` | a write to `INTR` at one of the three other places | a 1 in the data clears an edge there too |
| `PULSE` | how long a level has to last | every change that the model is told is an edge |
| `OVERRIDE-EDGE` | a new `IRQOVER` that changes what the interrupts see | makes an edge |
| `NONSECURE` | the interrupts of the non-secure side | its summaries read 0, and it has no line |

## State and scope

The model holds the control of each pin and its edges ([`state.sexp`](state.sexp)). It is told what the devices do and which levels the pads
have, and it says what each pad gets, what each device sees, and whether a processor is interrupted.

## Beside the RP2040

| What | RP2040 | RP2350 |
| --- | --- | --- |
| `OUTOVER` and `OEOVER` in the control of a pin | from bit 8 and from bit 12 | from bit 12 and from bit 14 |
| the clocks at a pin | function 8 | function 9 |
| the power signals of USB at a pin | function 9 | function 10 |
| function 8 | the clocks | the third programmable block |
| the raw interrupts | from `0x0F0` | from `0x230`, with summaries before them |
| the select of the flash memory | the second pin of its bank | the fourth, behind the two pins of USB |

A write of `OUTOVER` as for the RP2040 sets reserved bits here, and does nothing.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 32 rules: 22 the data sheet states, 10 that a board has to answer |
| `contract-obligations.sexp` | the same 32 as promises, each with a positive and a negative check in `crates/semulith-board/src/rp2350_io/checks.rs` |
| `expectations/` | 69 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
