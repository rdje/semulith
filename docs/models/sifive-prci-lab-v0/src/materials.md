# The materials bill

Everything `sifive-prci-lab-v0` is built from: chapter 6 (Clock Generation), sections 6.1 to 6.6 of one manual, and the dossier's own documents.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned specifications

{{#include materials/pinned-specifications.md}}

### `SIFIVE-FE310-G002`

SiFive's manual of the FE310-G002, chapter 6: the map of the block (Table 8), the registers of its two oscillators and of its PLL, and Figure 2, which shows in which
order the dividers and the choices follow each other.

**Does not supply:** which frequency belongs to which trim, when an oscillator is ready, what a PLL does outside of its ranges, and anything about `procmoncfg` but its name.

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

Four registers of settings. The frequencies of the ring and of the crystal are the board's. It records what else a model has to hold, and what not.

**Does not supply:** a value after a reset where the manual gives none.

### `requirements.sexp`

The 25 rules, each with its place in the manual.

**Does not supply:** freedom to choose. A rule that is not marked `defined` is an open point that a board has to answer.

### `contract-obligations.sexp`

The same 25 rules as promises to a board: contract `sifive-prci-v0`, version 0, each with a positive and a negative check.

**Does not supply:** a verdict. A board's definition uses these promises, and `BOARD-VERDICT` decides.

### `expectations/`

12 steps in 3 files, derived by hand from the manual.

**Does not supply:** a result. They say what the manual implies, and the model is held to them.
