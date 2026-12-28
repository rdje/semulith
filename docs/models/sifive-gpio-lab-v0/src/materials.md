# The materials bill

Everything `sifive-gpio-lab-v0` is built from: chapter 17 (General Purpose Input/Output Controller) of one manual, and the dossier's own documents.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned specifications

{{#include materials/pinned-specifications.md}}

### `SIFIVE-FE310-G002`

SiFive's manual of the FE310-G002, chapter 17: the map (Table 52), the text on each kind of register, the functions of each pin (Table 53), and Figure 9, the circuit of
one pin. Several rules are in the figure alone.

**Does not supply:** which signals of a pin each device of the chip controls, how long a pulse has to be, and what currents a drive strength gives. The data sheet has the last.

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

The registers, and the value of each pin behind its input gate, which the edges are taken from. It records what else a model has to hold, and what not.

**Does not supply:** a value after a reset where the manual gives none.

### `requirements.sexp`

The 25 rules, each with its place in the manual.

**Does not supply:** freedom to choose. A rule that is not marked `defined` is an open point that a board has to answer.

### `contract-obligations.sexp`

The same 25 rules as promises to a board: contract `sifive-gpio-v0`, version 0, each with a positive and a negative check.

**Does not supply:** a verdict. A board's definition uses these promises, and `BOARD-VERDICT` decides.

### `expectations/`

18 steps in 3 files, derived by hand from the manual.

**Does not supply:** a result. They say what the manual implies, and the model is held to them.
