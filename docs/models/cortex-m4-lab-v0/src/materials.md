# The materials bill

Everything `cortex-m4-lab-v0` is built from: three documents, and the dossier's own.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned specifications

{{#include materials/pinned-specifications.md}}

### `ARM-ARMV7M-DDI0403E`

The architecture: what each instruction does, in words and in pseudocode, and how exceptions, faults, priorities, the timer, the protected regions and the
floating-point unit work.

**Does not supply:** which options a processor has, or how long anything takes.

### `ARM-CORTEX-M4-100166-0001`

One processor of this architecture, in the revision that chips have: its options, tables with the cycles of each instruction, and how soon an interrupt is served.

**Does not supply:** how the time of a division depends on its operands, or the time to store the floating-point registers later.

### `NORDIC-NRF52833-PS-1V6`

The chip: which options its processor has.

**Does not supply:** anything about an instruction. It refers to Arm's manuals.

## Encodings and references

{{#include materials/encoding-tables.md}}

{{#include materials/reference-models.md}}

### `encoding.sexp`

There is **no such document in this unit**. The encodings and the operations are rows of `definitions/arm/v7m/`, and the crate `semulith-armv7m` is made from them.

**Does not supply:** anything, because it does not exist. A test of the crate holds the names in `profile.sexp` to the rows of the definition.

### `qemu-system-arm`

A second opinion on what a program sees, step by step on random programs.

**Does not supply:** cycles, sleep or the lockup.

### `llvm-mc`

A second opinion on what an instruction looks like in memory.

**Does not supply:** what it does.

## The internal contracts

{{#include materials/internal-contracts.md}}

### `profile.sexp`

The unit's declaration: the names of its instructions, its 82 decisions, and that its engine is a crate of its own.

**Does not supply:** the encodings. They are in `definitions/arm/v7m/`.

### `state.sexp`

Every register, with its value after a reset, and what else a step can depend on.

**Does not supply:** the memory. It belongs to the surroundings.

### `requirements.sexp`

The 82 rules, each with its place in a manual.

**Does not supply:** a rule for each instruction. One rule names them all, and their operations are the rows of the definition.

### `contract-obligations.sexp`

The same rules as promises, and the 6 things that the processor expects of its surroundings: contract `cortex-m4-env-v0`, version 0.

**Does not supply:** a verdict. A gate gives that, and none has.

### `guests/`

27 programs with a record for each step.

**Does not supply:** a second author. See [the evidence](evidence.md).

### `interactions.sexp`

Seven concerns, and for each pair of them the guests in which they meet.

**Does not supply:** every combination of three.
