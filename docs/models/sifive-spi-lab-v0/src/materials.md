# The materials bill

Everything `sifive-spi-lab-v0` is built from: chapter 19 (Serial Peripheral Interface) of one manual, and the dossier's own documents.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned specifications

{{#include materials/pinned-specifications.md}}

### `SIFIVE-FE310-G002`

SiFive's manual of the FE310-G002, chapter 19: the map (Table 65), a table for each register (Tables 66 to 89), the formula of the clock, four delays in
periods of it, and the three instances (Table 64). From these the cycle of each edge can be worked out.

**Does not supply:** how many frames the queues hold, in which order the bytes of an address go to the flash, how long a read of the window takes, and what a queue does that is full.

## Encodings and references

A device has no instruction encodings, and this one is compared with no reference model. The two tables say so.

{{#include materials/encoding-tables.md}}

{{#include materials/reference-models.md}}

## The internal contracts

{{#include materials/internal-contracts.md}}

### `profile.sexp`

The unit's declaration: its registers, the 54 decisions, and the `device-model` vehicle from which every instruction-shaped
check derives that it does not apply.

**Does not supply:** an address. The chip's map gives the block its place.

### `state.sexp`

Fifteen registers, two queues, the settings that are in force, and the transfer that is under way. It records what else a model has to hold, and what not.

**Does not supply:** a value after a reset where the manual gives none.

### `requirements.sexp`

The 54 rules, each with its place in the manual.

**Does not supply:** freedom to choose. A rule that is not marked `defined` is an open point that a board has to answer.

### `contract-obligations.sexp`

The same 54 rules as promises to a board: contract `sifive-spi-v0`, version 0, each with a positive and a negative check.

**Does not supply:** a verdict. A board's definition uses these promises, and `BOARD-VERDICT` decides.

### `expectations/`

19 steps in 4 files, derived by hand from the manual.

**Does not supply:** a result. They say what the manual implies, and the model is held to them.
