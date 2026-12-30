# The materials bill

Everything `nrf52833-acl-lab-v0` is built from: section 6.3 (ACL) of one product specification, and the dossier's own documents.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned specifications

{{#include materials/pinned-specifications.md}}

### `NORDIC-NRF52833-PS-1V6`

§6.3, the access control lists: eight regions, four permission schemes, two cycles until a region counts, and 24 registers. §2.3.2: registers that can
be written once. Section 6.1 says what all devices of the chip have in common: tasks, events, shortcuts and interrupts.

**Does not supply:** what regions with a page in common allow, what a size protects that is not one of whole pages, and how the lists and an erase of the whole flash go together.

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

The registers of the eight regions, and how long each one still waits. It records what else a model has to hold, and what not.

**Does not supply:** a value after a reset where the product specification gives none.

### `requirements.sexp`

The 29 rules, each with its place in the product specification.

**Does not supply:** freedom to choose. A rule that is not marked `defined` is an open point that a board has to answer.

### `contract-obligations.sexp`

The same 29 rules as promises to a board: contract `nrf52833-acl-v0`, version 0, each with a positive and a negative check.

**Does not supply:** a verdict. A board's definition uses these promises, and `BOARD-VERDICT` decides.

### `expectations/`

8 steps in 2 files, derived by hand from the product specification.

**Does not supply:** a result. They say what the product specification implies, and the model is held to them.
