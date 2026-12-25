# The materials bill

Everything `virtio-net-lab-v0` is built from: one specification, and the dossier's own documents.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned specifications

{{#include materials/pinned-specifications.md}}

### `VIRTIO-1.2`

The VIRTIO specification, version 1.2, Committee Specification 01: the registers, the start-up, the queues in memory, notifications in both
directions, and the header before each packet.

**Does not supply:** the base address, the interrupt's number and the card's own address, which optional features there are, how large the
queues are, when a packet goes out, what becomes of a packet that nobody has room for, or what the device does with a driver that breaks the rules.

## Encodings and references

A device has no instruction encodings, and this one is compared with no reference model. The two tables say so.

{{#include materials/encoding-tables.md}}

{{#include materials/reference-models.md}}

## The internal contracts

{{#include materials/internal-contracts.md}}

### `profile.sexp`

The unit's declaration: the 30 registers, the 59 decisions, and the `device-model` vehicle from which every instruction-shaped check derives
that it does not apply.

**Does not supply:** the machine's memory, the interrupt controller behind the line, or anybody at the other end of the wire.

### `state.sexp`

The registers, and what no register shows: the place in each of the two queues, and whether the device was notified. It records why each is
needed and why nothing else is.

**Does not supply:** what a driver finds after a reset in the registers that it writes itself. The specification does not say.

### `requirements.sexp`

The 59 rules, each with its place in the specification.

**Does not supply:** freedom to choose. A rule marked `unspecified` is an open point that a board has to answer.

### `contract-obligations.sexp`

The same 59 rules as promises to a board: contract `virtio-net-v0`, version 0, each with a positive and a negative check.

**Does not supply:** a verdict. A board's definition uses these promises, and `BOARD-VERDICT` decides.

### `expectations/`

Seventeen steps in three files (the start-up, packets that go out, packets that arrive), derived from the specification and not from the model.

**Does not supply:** a result. They are predictions, and the model is held to them.
