# The materials bill

Everything `rp2040-sys-lab-v0` is built from: sections 2.20 (Sysinfo), 2.21 (Syscfg) and 2.22 (TBMAN) of one data sheet, and the dossier's own documents.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned specifications

{{#include materials/pinned-specifications.md}}

### `RP2040-DS`

Raspberry Pi's data sheet of the RP2040, sections 2.20 to 2.22: the identity of the chip, the masks of the interrupt that cannot be masked, the
synchronisers of the pins, the debug ports, the power of the memories, and eleven registers. Section 2.1 says how every
register of the chip is reached: four places for each block, and no notice of how wide an access is.

**Does not supply:** the values that the registers of the identity read.

## Encodings and references

A device has no instruction encodings, and this one is compared with no reference model. The two tables say so.

{{#include materials/encoding-tables.md}}

{{#include materials/reference-models.md}}

## The internal contracts

{{#include materials/internal-contracts.md}}

### `profile.sexp`

The unit's declaration: its registers, the 25 decisions, and the `device-model` vehicle from which every instruction-shaped
check derives that it does not apply.

**Does not supply:** an address. The chip's map gives the block its place.

### `state.sexp`

What a program has written to the seven registers of SYSCFG, and what the processors show there. It records what else a model has to hold, and what not.

**Does not supply:** a value after a reset where the data sheet gives none.

### `requirements.sexp`

The 25 rules, each with its place in the data sheet.

**Does not supply:** freedom to choose. A rule that is not marked `defined` is an open point that a board has to answer.

### `contract-obligations.sexp`

The same 25 rules as promises to a board: contract `rp2040-sys-v0`, version 0, each with a positive and a negative check.

**Does not supply:** a verdict. A board's definition uses these promises, and `BOARD-VERDICT` decides.

### `expectations/`

8 steps in 2 files, derived by hand from the data sheet.

**Does not supply:** a result. They say what the data sheet implies, and the model is held to them.
