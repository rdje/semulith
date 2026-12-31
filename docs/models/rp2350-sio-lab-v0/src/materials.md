# The materials bill

Everything `rp2350-sio-lab-v0` is built from: section 3.1 (SIO) of one data sheet, and the dossier's own documents.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned specifications

{{#include materials/pinned-specifications.md}}

### `RP2350-DS`

Raspberry Pi's data sheet of the RP2350, section 3.1: the two sides, the pins, the locks, the mailboxes, the bells, the timer and the interpolators, with nine
programs and what they print. Section 3.2 has the numbers of the interrupts, Appendix A what the types in the tables mean, Appendix E a fault of the locks,
and section 2.1.5 what a narrow access does.

**Does not supply:** what the encoder for a video signal gives, how soon a word in a mailbox can be read, and what the interpolators do with settings that make no sense.

## Encodings and references

A device has no instruction encodings, and this one is compared with no reference model. The two tables say so.

{{#include materials/encoding-tables.md}}

{{#include materials/reference-models.md}}

## The internal contracts

{{#include materials/internal-contracts.md}}

### `profile.sexp`

The unit's declaration: its registers, the 72 decisions, and the `device-model` vehicle from which every instruction-shaped
check derives that it does not apply.

**Does not supply:** an address. The chip's map gives the block its place.

### `state.sexp`

What the processors have written, for each side the locks, the bells and the words on their way, the time, and for each processor two interpolators. It records what else a model has to hold, and what not.

**Does not supply:** a value after a reset where the data sheet gives none.

### `requirements.sexp`

The 72 rules, each with its place in the data sheet.

**Does not supply:** freedom to choose. A rule that is not marked `defined` is an open point that a board has to answer.

### `contract-obligations.sexp`

The same 72 rules as promises to a board: contract `rp2350-sio-v0`, version 0, each with a positive and a negative check.

**Does not supply:** a verdict. A board's definition uses these promises, and `BOARD-VERDICT` decides.

### `expectations/`

31 steps in 3 files, derived by hand from the data sheet.

**Does not supply:** a result. They say what the data sheet implies, and the model is held to them.
