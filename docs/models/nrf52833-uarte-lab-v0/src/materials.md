# The materials bill

Everything `nrf52833-uarte-lab-v0` is built from: section 6.32 (UARTE) of one product specification, and the dossier's own documents.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned specifications

{{#include materials/pinned-specifications.md}}

### `NORDIC-NRF52833-PS-1V6`

§6.32, the serial port: sending, receiving, the queue, flow control, errors, eighteen speeds, a typical value, and 34 registers. §4.6: buffers in the
memory. Section 6.1 says what all devices of the chip have in common: tasks, events, shortcuts and interrupts.

**Does not supply:** how many bytes the queue can hold, when a bit is read within its time, and what a second start does.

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

The registers, two buffers with their places in the memory, a byte on each of the two lines, and the queue. It records what else a model has to hold, and what not.

**Does not supply:** a value after a reset where the product specification gives none.

### `requirements.sexp`

The 72 rules, each with its place in the product specification.

**Does not supply:** freedom to choose. A rule that is not marked `defined` is an open point that a board has to answer.

### `contract-obligations.sexp`

The same 72 rules as promises to a board: contract `nrf52833-uarte-v0`, version 0, each with a positive and a negative check.

**Does not supply:** a verdict. A board's definition uses these promises, and `BOARD-VERDICT` decides.

### `expectations/`

20 steps in 3 files, derived by hand from the product specification.

**Does not supply:** a result. They say what the product specification implies, and the model is held to them.
