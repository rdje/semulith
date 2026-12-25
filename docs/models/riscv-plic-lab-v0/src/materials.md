# The materials bill

Everything `riscv-plic-lab-v0` is built from: one short specification, and the dossier's own documents.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned specifications

{{#include materials/pinned-specifications.md}}

### `RVI-PLIC`

The RISC-V Platform-Level Interrupt Controller specification, version 1.0.0: the memory map, priorities, pending and enable bits, thresholds,
claim and completion, and the gateways in front of them.

**Does not supply:** the base address, how many sources and contexts a machine has, how many priority bits, what a reset does, or what an
access of another width or at a reserved offset does.

## Encodings and references

A device has no instruction encodings, and this one is compared with no reference model. The two tables say so.

{{#include materials/encoding-tables.md}}

{{#include materials/reference-models.md}}

## The internal contracts

{{#include materials/internal-contracts.md}}

### `profile.sexp`

The unit's declaration: the five kinds of register, the 30 decisions, and the `device-model` vehicle from which every instruction-shaped
check derives that it does not apply.

**Does not supply:** the devices behind the sources, or the harts behind the contexts.

### `state.sexp`

The registers, and two bits for each source that no register shows. It records why each is needed and why nothing else is.

**Does not supply:** a value for any register after a reset. The specification gives none.

### `requirements.sexp`

The 30 rules, each with its place in the specification.

**Does not supply:** freedom to choose. A rule marked `unspecified` is an open point that a board has to answer.

### `contract-obligations.sexp`

The same 30 rules as promises to a board: contract `riscv-plic-v0`, version 0, each with a positive and a negative check.

**Does not supply:** a verdict. A board's definition uses these promises, and `BOARD-VERDICT` decides.

### `expectations/`

Twenty-two steps in four files (from request to completion, the threshold, a completion that does not count, two contexts), derived before the
model existed.

**Does not supply:** a result. They are predictions, and the model is held to them.
