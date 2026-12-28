# The materials bill

Everything `goldfish-rtc-lab-v0` is built from: hw/rtc/goldfish_rtc.c and the dossier's own documents.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned specifications

{{#include materials/pinned-specifications.md}}

### `QEMU-GOLDFISH-RTC-C`

QEMU's own code of the device: the eight registers (`goldfish_rtc_read`, `goldfish_rtc_write`), the alarm (`goldfish_rtc_set_alarm`,
`goldfish_rtc_interrupt`), the line (`goldfish_rtc_update`) and what a reset sets back (`goldfish_rtc_reset`).

**Does not supply:** how finely the time moves, how soon after its time an alarm rings, what an access of another size does, or an address.

### `QEMU-GOLDFISH-RTC-H`

The structure that holds the state of the device.

**Does not supply:** an initial value of anything.

### `ANDROID-GOLDFISH-HARDWARE`

The description by the authors of the Android emulator, for which the clock was made. It says why the low half is read first and the high half of an alarm is written first.

**Does not supply:** the four registers that QEMU has beside those five, or an alarm that rings.

## Encodings and references

A device has no instruction encodings, and this one is compared with no reference model. The two tables say so.

{{#include materials/encoding-tables.md}}

{{#include materials/reference-models.md}}

## The internal contracts

{{#include materials/internal-contracts.md}}

### `profile.sexp`

The unit's declaration: its registers, the 29 decisions, and the `device-model` vehicle from which every instruction-shaped
check derives that it does not apply.

**Does not supply:** an address. The board's map gives the block its place.

### `state.sexp`

The time, the alarm and the request. All of it is in the three records below. It records what else a model has to hold, and what not.

**Does not supply:** the date at which a machine is switched on.

### `requirements.sexp`

The 29 rules, each with the function that shows it.

**Does not supply:** freedom to choose. A rule that is not marked `source-specific` is an open point that a board has to answer.

### `contract-obligations.sexp`

The same 29 rules as promises to a board: contract `goldfish-rtc-v0`, version 0, each with a positive and a negative check.

**Does not supply:** a verdict. A board's definition uses these promises, and `BOARD-VERDICT` decides.

### `expectations/`

20 steps in 3 files, derived by hand from QEMU's code.

**Does not supply:** a result. They say what the code implies, and the model is held to them.
