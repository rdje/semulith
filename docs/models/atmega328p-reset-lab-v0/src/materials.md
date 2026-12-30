# The materials bill

Everything `atmega328p-reset-lab-v0` is built from: chapter 11 (System Control and Reset) of one data sheet, and the dossier's own documents.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned specifications

{{#include materials/pinned-specifications.md}}

### `MICROCHIP-ATMEGA328P-DS40002061A`

Microchip's data sheet of the ATmega328P, chapter 11: the four sources of a reset, the register with their flags, and the watchdog. Tables 29-11 and
29-12 have the levels of the supply, and chapter 28 the fuses. Section 8.5 says how every register
of the chip is reached: as a byte among the data, and some also by IN, OUT, SBI and CBI.

**Does not supply:** what very short pulses do, and how the clock of the watchdog and that of the processor see each other.

## Encodings and references

A device has no instruction encodings, and this one is compared with no reference model. The two tables say so.

{{#include materials/encoding-tables.md}}

{{#include materials/reference-models.md}}

## The internal contracts

{{#include materials/internal-contracts.md}}

### `profile.sexp`

The unit's declaration: its registers, the 36 decisions, and the `device-model` vehicle from which every instruction-shaped
check derives that it does not apply.

**Does not supply:** an address. The chip's map gives the block its place.

### `state.sexp`

Two registers, a counter for the watchdog, and what the board says about the pin and the supply. It records what else a model has to hold, and what not.

**Does not supply:** a value after a reset where the data sheet gives none.

### `requirements.sexp`

The 36 rules, each with its place in the data sheet.

**Does not supply:** freedom to choose. A rule that is not marked `defined` is an open point that a board has to answer.

### `contract-obligations.sexp`

The same 36 rules as promises to a board: contract `atmega328p-reset-v0`, version 0, each with a positive and a negative check.

**Does not supply:** a verdict. A board's definition uses these promises, and `BOARD-VERDICT` decides.

### `expectations/`

21 steps in 3 files, derived by hand from the data sheet.

**Does not supply:** a result. They say what the data sheet implies, and the model is held to them.
