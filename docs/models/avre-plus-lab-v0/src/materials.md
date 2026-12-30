# The materials bill

Everything `avre-plus-lab-v0` is built from: two documents, and the dossier's own.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned specifications

{{#include materials/pinned-specifications.md}}

### `MICROCHIP-AVR-ISA-DS40002198B`

The instructions: encoding, operation, flags and cycles of each.

**Does not supply:** what an interrupt does, where the stack begins, or how large the memories are.

### `MICROCHIP-ATMEGA328P-DS40002061A`

The chip: its processor's registers, its two memories, its interrupts and its sleep.

**Does not supply:** what an instruction does. It has a table of their names, and refers to the other manual.

## Encodings and references

{{#include materials/encoding-tables.md}}

{{#include materials/reference-models.md}}

### `encoding.sexp`

There is **no such document in this unit**. The encodings and the operations are rows of `definitions/avr/avre-plus.sexp`, and the crate `semulith-avr` is made from them.

**Does not supply:** anything, because it does not exist. A test of the crate holds the names in `profile.sexp` to the rows of the definition.

### `qemu-system-avr`

A second opinion on what a program sees, step by step on random programs.

**Does not supply:** cycles, interrupts or the sleep: the comparison does not have them.

## The internal contracts

{{#include materials/internal-contracts.md}}

### `profile.sexp`

The unit's declaration: the names of its instructions, its 47 decisions, and that its engine is a crate of its own.

**Does not supply:** the encodings. They are in `definitions/avr/avre-plus.sexp`.

### `state.sexp`

Every register, with its value after a reset, and what else a step can depend on.

**Does not supply:** the memories. They belong to the surroundings.

### `requirements.sexp`

The 47 rules, each with its place in a manual.

**Does not supply:** a rule for each instruction. One rule names them all, and their operations are the rows of the definition.

### `contract-obligations.sexp`

The same rules as promises, and the 8 things that the processor expects of its surroundings: contract `avre-plus-env-v0`, version 0.

**Does not supply:** a verdict. A gate gives that, and none has.

### `guests/`

21 programs with a record for each step.

**Does not supply:** a second author. See [the evidence](evidence.md).

### `interactions.sexp`

Five concerns, and for each pair of them the guests in which they meet.

**Does not supply:** every combination of three.
