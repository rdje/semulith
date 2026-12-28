# The materials bill

Everything `sifive-aon-lab-v0` is built from: sections 6.7 and 6.8 and the chapters 13 to 16 (Always-On Domain, Watchdog Timer, Power-Management Unit, Real-Time Clock) of one manual, and the dossier's own documents.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned specifications

{{#include materials/pinned-specifications.md}}

### `SIFIVE-FE310-G002`

SiFive's manual of the FE310-G002: the map of the domain (Table 36), the slow clock (Tables 14 and 15), and a chapter each for the watchdog, the power unit and the real-time
counter, with their circuits (Figures 6, 7 and 8).

**Does not supply:** where the causes are in `pmucause`, what two named registers do, what the registers marked X hold after a reset, and what a write to `pmusleep` does at a bad moment.

## Encodings and references

A device has no instruction encodings, and this one is compared with no reference model. The two tables say so.

{{#include materials/encoding-tables.md}}

{{#include materials/reference-models.md}}

## The internal contracts

{{#include materials/internal-contracts.md}}

### `profile.sexp`

The unit's declaration: its registers, the 48 decisions, and the `device-model` vehicle from which every instruction-shaped
check derives that it does not apply.

**Does not supply:** an address. The chip's map gives the block its place.

### `state.sexp`

Both counters with their settings, the backup registers, the two programs, where the power unit is in them, and the last two looks at a pin. It records what else a model has to hold, and what not.

**Does not supply:** a value after a reset where the manual gives none.

### `requirements.sexp`

The 48 rules, each with its place in the manual.

**Does not supply:** freedom to choose. A rule that is not marked `defined` is an open point that a board has to answer.

### `contract-obligations.sexp`

The same 48 rules as promises to a board: contract `sifive-aon-v0`, version 0, each with a positive and a negative check.

**Does not supply:** a verdict. A board's definition uses these promises, and `BOARD-VERDICT` decides.

### `expectations/`

28 steps in 4 files, derived by hand from the manual.

**Does not supply:** a result. They say what the manual implies, and the model is held to them.
