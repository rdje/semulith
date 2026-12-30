# The materials bill

Everything `nrf52833-timer-lab-v0` is built from: section 6.28 (TIMER) of one product specification, and the dossier's own documents.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned specifications

{{#include materials/pinned-specifications.md}}

### `NORDIC-NRF52833-PS-1V6`

§6.28, the timer: its two modes, the prescaler, captures and compares, the order of tasks, and 29 registers. Section 6.1 says what all devices of the
chip have in common: tasks, events, shortcuts and interrupts.

**Does not supply:** where the clock of 16 MHz comes from (§5.4), and how the interconnect finds a task (§6.15).

## Encodings and references

A device has no instruction encodings, and this one is compared with no reference model. The two tables say so.

{{#include materials/encoding-tables.md}}

{{#include materials/reference-models.md}}

## The internal contracts

{{#include materials/internal-contracts.md}}

### `profile.sexp`

The unit's declaration: its registers, the 37 decisions, and the `device-model` vehicle from which every instruction-shaped
check derives that it does not apply.

**Does not supply:** an address. The chip's map gives the block its place.

### `state.sexp`

A counter with the part of a step that has passed, whether it runs, six registers, and the settings. It records what else a model has to hold, and what not.

**Does not supply:** a value after a reset where the product specification gives none.

### `requirements.sexp`

The 37 rules, each with its place in the product specification.

**Does not supply:** freedom to choose. A rule that is not marked `defined` is an open point that a board has to answer.

### `contract-obligations.sexp`

The same 37 rules as promises to a board: contract `nrf52833-timer-v0`, version 0, each with a positive and a negative check.

**Does not supply:** a verdict. A board's definition uses these promises, and `BOARD-VERDICT` decides.

### `expectations/`

10 steps in 2 files, derived by hand from the product specification.

**Does not supply:** a result. They say what the product specification implies, and the model is held to them.
