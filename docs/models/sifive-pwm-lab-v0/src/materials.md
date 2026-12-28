# The materials bill

Everything `sifive-pwm-lab-v0` is built from: chapter 20 (Pulse Width Modulator) of one manual, and the dossier's own documents.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned specifications

{{#include materials/pinned-specifications.md}}

### `SIFIVE-FE310-G002`

SiFive's manual of the FE310-G002, chapter 20: the map (Table 91), the registers (Tables 92 to 98), the circuit (Figure 10), and two drawings of waveforms over time
(Figures 11 and 12), from which expected values can be read cycle by cycle.

**Does not supply:** what most registers hold after a reset, what a write to `pwms` does, and which of the text and the figure is right for the second half of a centred cycle.

## Encodings and references

A device has no instruction encodings, and this one is compared with no reference model. The two tables say so.

{{#include materials/encoding-tables.md}}

{{#include materials/reference-models.md}}

## The internal contracts

{{#include materials/internal-contracts.md}}

### `profile.sexp`

The unit's declaration: its registers, the 24 decisions, and the `device-model` vehicle from which every instruction-shaped
check derives that it does not apply.

**Does not supply:** an address. The chip's map gives the block its place.

### `state.sexp`

The settings, the count, four compare values, four pending bits, and one bit that holds them. It records what else a model has to hold, and what not.

**Does not supply:** a value after a reset where the manual gives none.

### `requirements.sexp`

The 24 rules, each with its place in the manual.

**Does not supply:** freedom to choose. A rule that is not marked `defined` is an open point that a board has to answer.

### `contract-obligations.sexp`

The same 24 rules as promises to a board: contract `sifive-pwm-v0`, version 0, each with a positive and a negative check.

**Does not supply:** a verdict. A board's definition uses these promises, and `BOARD-VERDICT` decides.

### `expectations/`

23 steps in 4 files, derived by hand from the manual.

**Does not supply:** a result. They say what the manual implies, and the model is held to them.
