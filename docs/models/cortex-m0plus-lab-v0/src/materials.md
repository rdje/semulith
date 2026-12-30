# The materials bill

Everything `cortex-m0plus-lab-v0` is built from: three documents, and the dossier's own.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned specifications

{{#include materials/pinned-specifications.md}}

### `ARM-ARMV6M-DDI0419E`

The architecture: what each instruction does, in words and in pseudocode, and how exceptions, priorities, the timer and the protected regions work.

**Does not supply:** which options a processor has, or how long anything takes.

### `ARM-CORTEX-M0P-DDI0484C`

One processor of this architecture: its options, a table with the cycles of each instruction, and how soon an interrupt is served.

**Does not supply:** the time of a return from an exception. It gives the entry only for the most urgent interrupt.

### `RP2040-DS`

The chip: which options its two processors have.

**Does not supply:** anything about an instruction. It refers to Arm's manuals.

## Encodings and references

{{#include materials/encoding-tables.md}}

{{#include materials/reference-models.md}}

### `encoding.sexp`

There is **no such document in this unit**. The encodings and the operations are rows of `definitions/arm/v6m.sexp`, and the crate `semulith-armv6m` is made from them.

**Does not supply:** anything, because it does not exist. A test of the crate holds the names in `profile.sexp` to the rows of the definition.

### `qemu-system-arm`

A second opinion on what a program sees, step by step on random programs.

**Does not supply:** cycles, sleep or the lockup, or a Cortex-M0+: its machines have a Cortex-M0 and a Cortex-M3.

## The internal contracts

{{#include materials/internal-contracts.md}}

### `profile.sexp`

The unit's declaration: the names of its instructions, its 50 decisions, and that its engine is a crate of its own.

**Does not supply:** the encodings. They are in `definitions/arm/v6m.sexp`.

### `state.sexp`

Every register, with its value after a reset, and what else a step can depend on.

**Does not supply:** the memory. It belongs to the surroundings.

### `requirements.sexp`

The 50 rules, each with its place in a manual.

**Does not supply:** a rule for each instruction. One rule names them all, and their operations are the rows of the definition.

### `contract-obligations.sexp`

The same rules as promises, and the 6 things that the processor expects of its surroundings: contract `cortex-m0plus-env-v0`, version 0.

**Does not supply:** a verdict. A gate gives that, and none has.

### `guests/`

16 programs with a record for each step.

**Does not supply:** a second author. See [the evidence](evidence.md).

### `interactions.sexp`

Six concerns, and for each pair of them the guests in which they meet.

**Does not supply:** every combination of three.
