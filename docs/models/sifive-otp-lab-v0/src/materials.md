# The materials bill

Everything `sifive-otp-lab-v0` is built from: chapter 12 (One-Time Programmable Memory Peripheral) of one manual, and the dossier's own documents.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned specifications

{{#include materials/pinned-specifications.md}}

### `SIFIVE-FE310-G002`

SiFive's manual of the FE310-G002, chapter 12: the map (Table 34), the lock with a listing of its use (§12.2), the times of a read (§12.4, Table 35), and the
procedure for the programming in nine steps (§12.6). Section 5.1.2 adds what the memory holds before.

**Does not supply:** how many bits most registers have, what seven signals of the memory do, how a word is read back, and what a pulse does that is not as the procedure has it.

## Encodings and references

A device has no instruction encodings, and this one is compared with no reference model. The two tables say so.

{{#include materials/encoding-tables.md}}

{{#include materials/reference-models.md}}

## The internal contracts

{{#include materials/internal-contracts.md}}

### `profile.sexp`

The unit's declaration: its registers, the 28 decisions, and the `device-model` vehicle from which every instruction-shaped
check derives that it does not apply.

**Does not supply:** an address. The chip's map gives the block its place.

### `state.sexp`

The memory, thirteen registers, and three times: of a read, of the voltages and of a pulse. It records what else a model has to hold, and what not.

**Does not supply:** a value after a reset where the manual gives none.

### `requirements.sexp`

The 28 rules, each with its place in the manual.

**Does not supply:** freedom to choose. A rule that is not marked `defined` is an open point that a board has to answer.

### `contract-obligations.sexp`

The same 28 rules as promises to a board: contract `sifive-otp-v0`, version 0, each with a positive and a negative check.

**Does not supply:** a verdict. A board's definition uses these promises, and `BOARD-VERDICT` decides.

### `expectations/`

14 steps in 3 files, derived by hand from the manual.

**Does not supply:** a result. They say what the manual implies, and the model is held to them.
