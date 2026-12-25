# The materials bill

Everything `virtio-blk-lab-v0` is built from: one specification, and the dossier's own documents.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned specifications

{{#include materials/pinned-specifications.md}}

### `VIRTIO-1.2`

The VIRTIO specification, version 1.2, Committee Specification 01: the registers, the start-up, the queue in memory, notifications in both
directions, and the requests of a disk.

**Does not supply:** the base address and the interrupt's number, which optional features there are, how large the queue and the disk are, when a
request is carried out, or what the device does with a driver that breaks the rules.

## Encodings and references

A device has no instruction encodings, and this one is compared with no reference model. The two tables say so.

{{#include materials/encoding-tables.md}}

{{#include materials/reference-models.md}}

## The internal contracts

{{#include materials/internal-contracts.md}}

### `profile.sexp`

The unit's declaration: the 30 registers, the 57 decisions, and the `device-model` vehicle from which every instruction-shaped check derives
that it does not apply.

**Does not supply:** the machine's memory, or the interrupt controller behind the line.

### `state.sexp`

The registers, and what no register shows: the disk in two parts, the place in the queue, and whether the device was notified. It records why each is
needed and why nothing else is.

**Does not supply:** what a driver finds after a reset in the registers that it writes itself. The specification does not say.

### `requirements.sexp`

The 57 rules, each with its place in the specification.

**Does not supply:** freedom to choose. A rule marked `unspecified` is an open point that a board has to answer.

### `contract-obligations.sexp`

The same 57 rules as promises to a board: contract `virtio-blk-v0`, version 0, each with a positive and a negative check.

**Does not supply:** a verdict. A board's definition uses these promises, and `BOARD-VERDICT` decides.

### `expectations/`

Twenty-three steps in four files (the start-up, reads, the other requests, a loss of power), derived before the model existed.

**Does not supply:** a result. They are predictions, and the model is held to them.
