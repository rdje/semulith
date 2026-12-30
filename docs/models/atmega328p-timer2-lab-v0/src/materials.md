# The materials bill

Everything `atmega328p-timer2-lab-v0` is built from: chapter 18 (8-bit Timer/Counter2 with PWM and Asynchronous Operation) of one data sheet, and the dossier's own documents.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned specifications

{{#include materials/pinned-specifications.md}}

### `MICROCHIP-ATMEGA328P-DS40002061A`

Microchip's data sheet of the ATmega328P, chapter 18: the counter of chapter 15 once more, with a prescaler of its own and a crystal. The two chapters
were compared sentence by sentence, and the dossier says by reference to timer 0 what is the same. Section 8.5 says how every register
of the chip is reached: as a byte among the data, and some also by IN, OUT, SBI and CBI.

**Does not supply:** what the registers hold after the clock was changed, and what a second store does while the first one waits.

## Encodings and references

A device has no instruction encodings, and this one is compared with no reference model. The two tables say so.

{{#include materials/encoding-tables.md}}

{{#include materials/reference-models.md}}

## The internal contracts

{{#include materials/internal-contracts.md}}

### `profile.sexp`

The unit's declaration: its registers, the 29 decisions, and the `device-model` vehicle from which every instruction-shaped
check derives that it does not apply.

**Does not supply:** an address. The chip's map gives the block its place.

### `state.sexp`

Eight registers and the state of timer 0, a prescaler of ten bits, five stores that can wait, and the flags on their way to the program. It records what else a model has to hold, and what not.

**Does not supply:** a value after a reset where the data sheet gives none.

### `requirements.sexp`

The 29 rules, each with its place in the data sheet.

**Does not supply:** freedom to choose. A rule that is not marked `defined` is an open point that a board has to answer.

### `contract-obligations.sexp`

The same 29 rules as promises to a board: contract `atmega328p-timer2-v0`, version 0, each with a positive and a negative check.

**Does not supply:** a verdict. A board's definition uses these promises, and `BOARD-VERDICT` decides.

### `expectations/`

23 steps in 3 files, derived by hand from the data sheet.

**Does not supply:** a result. They say what the data sheet implies, and the model is held to them.
