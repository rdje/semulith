# The materials bill

Everything `lsm303agr-lab-v0` is built from: chapters 1 to 8 of one data sheet, and the dossier's own documents.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned specifications

{{#include materials/pinned-specifications.md}}

### `ST-LSM303AGR-DS11`

Chapters 1 to 8 of STMicroelectronics' data sheet: how the sensor is reached over two wires, its 59 registers, its rates and scales, its buffer, its interrupts, and what it does with power.

**Does not supply:** how the high-pass filter, the search for clicks and the sleep at rest work, which temperature the thermometer calls 0, and how much a single sensor is wrong. The interface SPI is in the data sheet, and not in the unit.

## Encodings and references

A device has no instruction encodings, and this one is compared with no reference model. The two tables say so.

{{#include materials/encoding-tables.md}}

{{#include materials/reference-models.md}}

## The internal contracts

{{#include materials/internal-contracts.md}}

### `profile.sexp`

The unit's declaration: its registers, the 85 decisions, and the `device-model` vehicle from which every instruction-shaped
check derives that it does not apply.

**Does not supply:** the pins that a board connects it to.

### `state.sexp`

The settings, the last set of each half, the buffer, what is new, the time until the next set, and the transfer on the two wires. It records what else a model has to hold, and what not.

**Does not supply:** a value after a reset where the data sheet gives none.

### `requirements.sexp`

The 85 rules, each with its place in the data sheet.

**Does not supply:** freedom to choose. A rule that is not marked `defined` is an open point that a board has to answer.

### `contract-obligations.sexp`

The same 85 rules as promises to a board: contract `lsm303agr-v0`, version 0, each with a positive and a negative check.

**Does not supply:** a verdict. A board's definition uses these promises, and `BOARD-VERDICT` decides.

### `expectations/`

26 steps in 3 files, derived by hand from the data sheet.

**Does not supply:** a result. They say what the data sheet implies, and the model is held to them.
