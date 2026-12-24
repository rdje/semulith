# The materials bill

Everything `sifive-test-lab-v0` is built from: two source files of QEMU, and the dossier's own documents.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned sources

They are the only description of the device held here. SiFive published none, so the unit's authority is one implementation, an
execution environment, and not an architecture.

The files are under the GPL, version 2 or later, and nothing of them is redistributed. The dossier says in its own words what the device
does, and the model is written from the dossier.

{{#include materials/pinned-specifications.md}}

### `QEMU-SIFIVE-TEST-C`

The device itself, at commit `9c88811b`: the size of its region, the two halves of a write, what each status asks for, the value of a
read, and the widths it takes.

**Does not supply:** what an access of another width does, when the machine stops, or what a reset sets back.

### `QEMU-SIFIVE-TEST-H`

Its header: the three status values.

**Does not supply:** the address. The machine gives it.

## Encodings and references

A device has no instruction encodings, and this one is compared with no reference model. The two tables say so.

{{#include materials/encoding-tables.md}}

{{#include materials/reference-models.md}}

## The internal contracts

{{#include materials/internal-contracts.md}}

### `profile.sexp`

The unit's declaration: the one register, the 13 decisions, and the `device-model` vehicle from which every instruction-shaped check
derives that it does not apply.

**Does not supply:** a claim about any real part's power or reset control.

### `state.sexp`

One request, or none, held until the board acts on it.

**Does not supply:** a trace of the writes that did nothing. The model counts them for its user, and no program can see the count.

### `requirements.sexp`

The 13 rules, each with the function of the source that shows it.

**Does not supply:** freedom to choose. A rule marked `unspecified` is an open point that a board has to answer.

### `contract-obligations.sexp`

The same 13 rules as promises to a board: contract `sifive-test-v0`, version 0, each with a positive and a negative check.

**Does not supply:** a verdict. The board's definition uses these promises, and `BOARD-VERDICT` decides.

### `expectations/`

Nine writes and what each asks for, derived before the model existed.

**Does not supply:** a result. They are predictions, and the model is held to them.
