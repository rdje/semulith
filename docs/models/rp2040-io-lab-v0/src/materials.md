# The materials bill

Everything `rp2040-io-lab-v0` is built from: section 2.19 (GPIO) without its pads of one data sheet, and the dossier's own documents.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned specifications

{{#include materials/pinned-specifications.md}}

### `RP2040-DS`

Raspberry Pi's data sheet of the RP2040, section 2.19: the functions of 30 pins and of the six for the flash memory, the four signals of a pin and how each can be
changed, and its interrupts. Section 2.1 says how every
register of the chip is reached: four places for each block, and no notice of how wide an access is.

**Does not supply:** what a number does that names no function, how short a pulse may be, and what a device sees that no pin belongs to.

## Encodings and references

A device has no instruction encodings, and this one is compared with no reference model. The two tables say so.

{{#include materials/encoding-tables.md}}

{{#include materials/reference-models.md}}

## The internal contracts

{{#include materials/internal-contracts.md}}

### `profile.sexp`

The unit's declaration: its registers, the 30 decisions, and the `device-model` vehicle from which every instruction-shaped
check derives that it does not apply.

**Does not supply:** an address. The chip's map gives the block its place.

### `state.sexp`

For each pin its control, its two edges, what its function does, and the level at its pad; for each of three that are interrupted, what is enabled and forced. It records what else a model has to hold, and what not.

**Does not supply:** a value after a reset where the data sheet gives none.

### `requirements.sexp`

The 30 rules, each with its place in the data sheet.

**Does not supply:** freedom to choose. A rule that is not marked `defined` is an open point that a board has to answer.

### `contract-obligations.sexp`

The same 30 rules as promises to a board: contract `rp2040-io-v0`, version 0, each with a positive and a negative check.

**Does not supply:** a verdict. A board's definition uses these promises, and `BOARD-VERDICT` decides.

### `expectations/`

49 steps in 3 files, derived by hand from the data sheet.

**Does not supply:** a result. They say what the data sheet implies, and the model is held to them.
