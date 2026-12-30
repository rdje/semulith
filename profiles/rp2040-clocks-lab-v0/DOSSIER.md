# DOSSIER — `rp2040-clocks-lab-v0` (EXPERIMENTAL)

The **clock generators** of Raspberry Pi's RP2040. Opened by `MCU-RP2040.2` (`2026-12-30`,
[`docs/tasks/MCU-RP2040.md`](../../docs/tasks/MCU-RP2040.md)): every
program for this chip sets them first: the processors run from one of these clocks, and so does each device.

## The block

Offsets from the block's base, which the chip puts at `0x4000_8000`. Each register is there three times more, at `+ 0x1000`, `+ 0x2000` and
`+ 0x3000`, where a write toggles, sets and clears single bits.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `clk_gpout0_ctrl` | the first clock for a pin: its source and its switches |
| `0x004` | `clk_gpout0_div` | the first clock for a pin: its divisor |
| `0x008` | `clk_gpout0_selected` | the first clock for a pin: the source at its output |
| `0x00c` | `clk_gpout1_ctrl` | the second one: its source and its switches |
| `0x010` | `clk_gpout1_div` | the second one: its divisor |
| `0x014` | `clk_gpout1_selected` | the second one: the source at its output |
| `0x018` | `clk_gpout2_ctrl` | the third one: its source and its switches |
| `0x01c` | `clk_gpout2_div` | the third one: its divisor |
| `0x020` | `clk_gpout2_selected` | the third one: the source at its output |
| `0x024` | `clk_gpout3_ctrl` | the fourth one: its source and its switches |
| `0x028` | `clk_gpout3_div` | the fourth one: its divisor |
| `0x02c` | `clk_gpout3_selected` | the fourth one: the source at its output |
| `0x030` | `clk_ref_ctrl` | the reference clock: its source and its switches |
| `0x034` | `clk_ref_div` | the reference clock: its divisor |
| `0x038` | `clk_ref_selected` | the reference clock: the source at its output |
| `0x03c` | `clk_sys_ctrl` | the system clock: its source and its switches |
| `0x040` | `clk_sys_div` | the system clock: its divisor |
| `0x044` | `clk_sys_selected` | the system clock: the source at its output |
| `0x048` | `clk_peri_ctrl` | the clock of the serial devices: its source and its switches |
| `0x050` | `clk_peri_selected` | the clock of the serial devices: the source at its output |
| `0x054` | `clk_usb_ctrl` | the clock of USB: its source and its switches |
| `0x058` | `clk_usb_div` | the clock of USB: its divisor |
| `0x05c` | `clk_usb_selected` | the clock of USB: the source at its output |
| `0x060` | `clk_adc_ctrl` | the clock of the converter: its source and its switches |
| `0x064` | `clk_adc_div` | the clock of the converter: its divisor |
| `0x068` | `clk_adc_selected` | the clock of the converter: the source at its output |
| `0x06c` | `clk_rtc_ctrl` | the clock of the date and time: its source and its switches |
| `0x070` | `clk_rtc_div` | the clock of the date and time: its divisor |
| `0x074` | `clk_rtc_selected` | the clock of the date and time: the source at its output |
| `0x078` | `clk_sys_resus_ctrl` | the revival of the system clock |
| `0x07c` | `clk_sys_resus_status` | whether it was revived |
| `0x080` | `fc0_ref_khz` | the frequency of the reference clock, as the program states it |
| `0x084` | `fc0_min_khz` | the lower limit |
| `0x088` | `fc0_max_khz` | the upper limit |
| `0x08c` | `fc0_delay` | the delay before a measurement |
| `0x090` | `fc0_interval` | how long it takes |
| `0x094` | `fc0_src` | which clock is measured; a write starts it |
| `0x098` | `fc0_status` | how the measurement is |
| `0x09c` | `fc0_result` | the frequency in 1/32 kHz |
| `0x0a0` | `wake_en0` | which parts have their clock while the system is awake |
| `0x0a4` | `wake_en1` | the other parts |
| `0x0a8` | `sleep_en0` | which parts have it while the system sleeps |
| `0x0ac` | `sleep_en1` | the other parts |
| `0x0b0` | `enabled0` | which parts have it now |
| `0x0b4` | `enabled1` | the other parts |
| `0x0b8` | `intr` | the interrupt as it is |
| `0x0bc` | `inte` | whether it goes through |
| `0x0c0` | `intf` | forces it |
| `0x0c4` | `ints` | the interrupt as the processors see it |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/rp2040_clocks.rs`, and the rules that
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
| `SOURCE-UNNAMED` | a source without a name | no clock |
| `SWITCH-DELAY` | how long a change of `SRC` takes | two cycles of the reference clock; until then the old source drives the clock and `SELECTED` reads 0 |
| `SWITCH-AGAIN` | another change during a switch | the two cycles begin anew |
| `SWITCH-STOPPED` | a switch to a source that stands | it is done like any other, and there is no clock; while the reference clock stands, no switch ends |
| `GLITCH` | a new auxiliary source for a clock that runs from the old one | works at once and does no harm; the model counts it |
| `KILL-AFTER` | a killed clock after `KILL` is cleared | runs if `ENABLE` is set |
| `DIV-0` | a whole number of 0 in a divisor | 65,536, as the tables say |
| `DIV-LOW` | a divisor between 1 and 2 | 1 |
| `ALWAYS-READ` | the bits of the bus and of this block in `WAKE_EN0` | read what was written |
| `RESUS-SLOW` | a system clock that runs too slowly | is revived if less than one of its cycles falls into the time |
| `RESUS-DIVIDER` | the divider of a revived clock | does not count |
| `RESUS-SELECTED` | `SELECTED` after a revival | goes on showing the choice in `SRC` |
| `CLEAR-STAYS` | `CLEAR` while it stays set | nothing is revived, not even by `FRCE` |
| `COUNT-ROUND` | how a measurement is rounded | it counts the whole cycles in its time |
| `COUNT-NO-REFERENCE` | a stated reference of 0 kHz | the time is over at once, and the result is 0 |
| `COUNT-FRACTION` | the fraction in the comparison with the limits | counts |
| `COUNT-EARLY` | the result before `DONE` | reads 0 |
| `COUNT-DIED` | `DONE` for a clock that stands | comes at the end of the time, with `DIED` and `FAIL` |
| `COUNT-WAITING` | `RUNNING` and `WAITING` | `RUNNING` from the start until `DONE`, and `WAITING` during the delay |
| `COUNT-AGAIN` | a write during a measurement | a write to `FC0_SRC` begins a new one; the time and the delay are those of the start, the limits those of the end |

## State and scope

The model holds what a program has written ([`state.sexp`](state.sexp)) and is told how fast its sources are. Time is the cycles of the reference
clock. It says how fast each of the ten clocks is, and which parts of the chip have theirs.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 51 rules: 27 the data sheet states, 24 that a board has to answer |
| `contract-obligations.sexp` | the same 51 as promises, each with a positive and a negative check in `crates/semulith-board/src/rp2040_clocks/checks.rs` |
| `expectations/` | 24 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
