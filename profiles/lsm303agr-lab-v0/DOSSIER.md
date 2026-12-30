# DOSSIER — `lsm303agr-lab-v0` (EXPERIMENTAL)

The **LSM303AGR** of STMicroelectronics, a sensor for acceleration and for the magnetic field. Opened by `MCU-NRF52833.4` (`2026-12-30`,
[`docs/tasks/MCU-NRF52833.md`](../../docs/tasks/MCU-NRF52833.md)): the micro:bit V2 has it, and a program learns from it how the board lies,
how it is moved, and where north is.

## The part

Two devices share a case and two wires. A program that is the master of the wires sends an address, then the number of a register, and then
it writes bytes or reads them. Each half measures at a rate of its own and tells by a bit, or by a pin, that a new set is there.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x007` | `status_reg_aux_a` | whether there is a new temperature |
| `0x00c` | `out_temp_l_a` | nothing, with a temperature of 8 bits |
| `0x00d` | `out_temp_h_a` | the temperature |
| `0x00e` | `int_counter_reg_a` | a counter that nobody explains |
| `0x00f` | `who_am_i_a` | the name of this half |
| `0x01f` | `temp_cfg_reg_a` | the switch of the thermometer |
| `0x020` | `ctrl_reg1_a` | the rate, the 8 bits, and a switch for each direction |
| `0x021` | `ctrl_reg2_a` | the high-pass filter |
| `0x022` | `ctrl_reg3_a` | what the first pin tells |
| `0x023` | `ctrl_reg4_a` | the range, the 12 bits, the order of the bytes, the self-test |
| `0x024` | `ctrl_reg5_a` | the switch of the buffer, and what the generators keep |
| `0x025` | `ctrl_reg6_a` | what the second pin tells, and the sense of both |
| `0x026` | `reference_a` | a reference for the filter |
| `0x027` | `status_reg_a` | what is new, and what was lost |
| `0x028` | `out_x_l_a` | acceleration along X, lower byte |
| `0x029` | `out_x_h_a` | its upper byte |
| `0x02a` | `out_y_l_a` | acceleration along Y, lower byte |
| `0x02b` | `out_y_h_a` | its upper byte |
| `0x02c` | `out_z_l_a` | acceleration along Z, lower byte |
| `0x02d` | `out_z_h_a` | its upper byte |
| `0x02e` | `fifo_ctrl_reg_a` | the mode of the buffer, and its watermark |
| `0x02f` | `fifo_src_reg_a` | how many sets wait |
| `0x030` | `int1_cfg_a` | the events of the first generator |
| `0x031` | `int1_src_a` | what it has found |
| `0x032` | `int1_ths_a` | its threshold |
| `0x033` | `int1_duration_a` | its duration |
| `0x034` | `int2_cfg_a` | the events of the second generator |
| `0x035` | `int2_src_a` | what it has found |
| `0x036` | `int2_ths_a` | its threshold |
| `0x037` | `int2_duration_a` | its duration |
| `0x038` | `click_cfg_a` | the search for clicks |
| `0x039` | `click_src_a` | what it has found |
| `0x03a` | `click_ths_a` | its threshold |
| `0x03b` | `time_limit_a` | how long a click may last |
| `0x03c` | `time_latency_a` | the pause after it |
| `0x03d` | `time_window_a` | when the second one has to come |
| `0x03e` | `act_ths_a` | the threshold for sleep |
| `0x03f` | `act_dur_a` | how long until it sleeps |
| `0x045` | `offset_x_reg_l_m` | what is subtracted along X, lower byte |
| `0x046` | `offset_x_reg_h_m` | its upper byte |
| `0x047` | `offset_y_reg_l_m` | the same along Y |
| `0x048` | `offset_y_reg_h_m` | its upper byte |
| `0x049` | `offset_z_reg_l_m` | the same along Z |
| `0x04a` | `offset_z_reg_h_m` | its upper byte |
| `0x04f` | `who_am_i_m` | the name of this half |
| `0x060` | `cfg_reg_a_m` | the mode and the rate |
| `0x061` | `cfg_reg_b_m` | the filter, the cancellation of the offset, and what is compared |
| `0x062` | `cfg_reg_c_m` | what the pin tells, the order of the bytes, the self-test |
| `0x063` | `int_ctrl_reg_m` | which directions are compared, and the sense of the interrupt |
| `0x064` | `int_source_reg_m` | what was found |
| `0x065` | `int_ths_l_reg_m` | the threshold, lower byte |
| `0x066` | `int_ths_h_reg_m` | its upper byte |
| `0x067` | `status_reg_m` | what is new, and what was lost |
| `0x068` | `outx_l_reg_m` | the field along X, lower byte |
| `0x069` | `outx_h_reg_m` | its upper byte |
| `0x06a` | `outy_l_reg_m` | the field along Y, lower byte |
| `0x06b` | `outy_h_reg_m` | its upper byte |
| `0x06c` | `outz_l_reg_m` | the field along Z, lower byte |
| `0x06d` | `outz_h_reg_m` | its upper byte |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/lsm303agr.rs`. How a part
listens on two wires is in `crates/semulith-board/src/two_wire.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the part has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `READ-ALONE` | a read without the name of a register | goes on where the last transfer stopped |
| `OTHER-HALF` | a register of the other half | reads 0, ignores the write, and counts it |
| `RESERVED` | a reserved register | reads 0, ignores the write, and counts it |
| `READ-ONLY` | a write to a register that can only be read | is ignored, and counted |
| `ABSENT-BITS` | bits without a name | read 0 |
| `RATE-OTHER` | the rates that the table does not have | the sensor is off |
| `MODE-BOTH` | LPen together with HR | as LPen alone |
| `FIRST-SET` | the first set | comes at the end of the turn-on time, and the next one a period later |
| `CHANGE-RATE` | another rate | the next set comes one new period after the write |
| `ROUNDING` | a value between two steps | the lower one |
| `OVERLOAD` | more than the range | the end of the range |
| `AXIS-OFF` | a direction that is off | its registers keep their last value, and it is never new |
| `STATUS-READ` | what clears a bit of STATUS_REG | the read of the direction's upper register, 0x29 for X. The bits for all go with the last direction |
| `SELF-TEST` | the self-test | adds 400 thousandths of g or takes them away, and adds 200 thousandths of a gauss |
| `TEMPERATURE-ZERO` | the temperature of the value 0 | 25 degrees |
| `COUNTER` | `INT_COUNTER_REG_A` | 0 |
| `BOOT` | `BOOT` and `REBOOT` | change nothing, and read 0 at once |
| `FILTER` | the high-pass filter | lets everything through |
| `CLICK` | clicks | are never found |
| `SLEEP` | the sleep of a sensor at rest | never comes |
| `BUFFER-NEXT` | the end of a set in the buffer | the read of 0x2d |
| `BUFFER-COUNT-FULL` | the number of sets when there are 32 | 31 |
| `WATERMARK` | the watermark | is passed with one set more than `FTH` |
| `BUFFER-EMPTY` | a read from an empty buffer | the last set again |
| `WATCH-SIGN` | the sign of a value for the events | does not count |
| `WATCH-SOURCE` | an event that is not enabled | is not shown |
| `PIN-READY` | `I1_DRDY2` | the same as `I1_DRDY1` |
| `FIELD-OVERFLOW` | `MROI` | is set by a field beyond the range |
| `FIELD-PIN-OFF` | the pin INT_MAG without a use | is not driven |
| `FIELD-QUALITY` | the filters of the field | change nothing |

## State and scope

The model keeps what a program has written, the last set of each half, 32 sets in the buffer, and the time until the next one
([`state.sexp`](state.sexp)). What the sensor feels is given from outside as whole numbers: thousandths of g, thousandths of a gauss, and
quarters of a degree. A model without noise gives the same registers for the same numbers.

The interface SPI is left out: a board that uses it has to add it.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 85 rules: 55 the data sheet states, 30 that a board has to answer |
| `contract-obligations.sexp` | the same 85 as promises, each with a positive and a negative check in `crates/semulith-board/src/lsm303agr/checks.rs` |
| `expectations/` | 26 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
