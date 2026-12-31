# The materials bill

Everything `rp2350-pads-lab-v0` is built from: sections 9.3, 9.6 (Pads), 9.7, 9.11.3 and 9.11.4 of one data sheet, and the dossier's own documents.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned specifications

{{#include materials/pinned-specifications.md}}

### `RP2350-DS`

Raspberry Pi's data sheet of the RP2350, sections 9.3, 9.6, 9.7, 9.11.3 and 9.11.4: the outputs and inputs of the pads, their pulls, the mode that keeps a level,
the latches, and 58 registers. Section 2.1 says how every
register of the chip is reached: four places for each block, and no notice of how wide an access is.

**Does not supply:** what the chip sees where an input is off, and which level a pad has that nothing drives, or that two parts drive, and what a write reaches that shuts a latch.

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

The register of each pad, what its latch holds, the voltage of each bank, the level of each pad, and what drives it from both sides. It records what else a model has to hold, and what not.

**Does not supply:** a value after a reset where the data sheet gives none.

### `requirements.sexp`

The 30 rules, each with its place in the data sheet.

**Does not supply:** freedom to choose. A rule that is not marked `defined` is an open point that a board has to answer.

### `contract-obligations.sexp`

The same 30 rules as promises to a board: contract `rp2350-pads-v0`, version 0, each with a positive and a negative check.

**Does not supply:** a verdict. A board's definition uses these promises, and `BOARD-VERDICT` decides.

### `expectations/`

20 steps in 3 files, derived by hand from the data sheet.

**Does not supply:** a result. They say what the data sheet implies, and the model is held to them.
