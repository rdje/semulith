# The materials bill

Everything `sifive-clint-lab-v0` is built from: a chapter of one manual, a section of another, and the dossier's own documents.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned specifications

{{#include materials/pinned-specifications.md}}

### `SIFIVE-FU540-C000`

The FU540-C000 manual v1p5, chapter 9: the register map (Table 37), `msip`, `mtime` and `mtimecmp`, and what a reset does to each. It
is the same file that [`sifive-uart-lab-v0`](../../sifive-uart-lab-v0/src/materials.md) reads for its serial port.

Table 37 has a misprint. Its first reserved row repeats the addresses of the second. The gap it stands for, `0x2000014` to
`0x2003fff`, is treated as reserved (`REQ-D-CLINT-RESERVED`).

**Does not supply:** what an access of another width or at a reserved offset does, what `mtimecmp` holds after power-on, or how the
clock relates to instructions.

### `RVP-MACHINE`

The RISC-V machine-level ISA 1.13, §2.1.2.1: the comparison is unsigned, the count wraps around, and a 32-bit write changes one half. The manual
leaves these out.

**Does not supply:** any address. It says that the platform gives them.

## Encodings and references

A device has no instruction encodings, and this one is compared with no reference model. The two tables say so.

{{#include materials/encoding-tables.md}}

{{#include materials/reference-models.md}}

## The internal contracts

{{#include materials/internal-contracts.md}}

### `profile.sexp`

The unit's declaration: the three kinds of register, the 18 decisions, and the `device-model` vehicle from which every instruction-shaped
check derives that it does not apply.

**Does not supply:** the clock that drives `mtime`, or the delegation of the interrupts to supervisor mode, which is the processor's.

### `state.sexp`

One counter, and two values for each hart. It records why nothing else is needed: both interrupt levels are functions of these.

**Does not supply:** a value for `mtimecmp` after power-on. The manual gives none.

### `requirements.sexp`

The 18 rules, each with its place in a source.

**Does not supply:** freedom to choose. A rule marked `unspecified` is an open point that a board has to answer.

### `contract-obligations.sexp`

The same 18 rules as promises to a board: contract `sifive-clint-v0`, version 0, each with a positive and a negative check.

**Does not supply:** a verdict. The board's definition uses these promises, and `BOARD-VERDICT` decides.

### `expectations/`

Fourteen steps in three files (the timer, the software interrupt, a compare value written in halves), derived before the model existed.

**Does not supply:** a result. They are predictions, and the model is held to them.
