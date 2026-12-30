# The materials bill

Everything `rp2040-xip-lab-v0` is built from: section 2.6.3 (Flash) of one data sheet, and the dossier's own documents.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned specifications

{{#include materials/pinned-specifications.md}}

### `RP2040-DS`

Raspberry Pi's data sheet of the RP2040, section 2.6.3: the windows of the flash memory, the cache, its flush, its use as memory, two counters, the stream
with its queue, and eight registers. Its appendix has the erratum RP2040-E9, about a program that starts in the memory of the cache. Section 2.1 says how every
register of the chip is reached: four places for each block, and no notice of how wide an access is.

**Does not supply:** which line gives way to a new one, how the two words of a line are read, and how long a flush takes.

## Encodings and references

A device has no instruction encodings, and this one is compared with no reference model. The two tables say so.

{{#include materials/encoding-tables.md}}

{{#include materials/reference-models.md}}

## The internal contracts

{{#include materials/internal-contracts.md}}

### `profile.sexp`

The unit's declaration: its registers, the 68 decisions, and the `device-model` vehicle from which every instruction-shaped
check derives that it does not apply.

**Does not supply:** an address. The chip's map gives the block its place.

### `state.sexp`

The lines of the cache with their addresses, what a flush, an access and the stream still have to do, the counters, and the queue. It records what else a model has to hold, and what not.

**Does not supply:** a value after a reset where the data sheet gives none.

### `requirements.sexp`

The 68 rules, each with its place in the data sheet.

**Does not supply:** freedom to choose. A rule that is not marked `defined` is an open point that a board has to answer.

### `contract-obligations.sexp`

The same 68 rules as promises to a board: contract `rp2040-xip-v0`, version 0, each with a positive and a negative check.

**Does not supply:** a verdict. A board's definition uses these promises, and `BOARD-VERDICT` decides.

### `expectations/`

17 steps in 3 files, derived by hand from the data sheet.

**Does not supply:** a result. They say what the data sheet implies, and the model is held to them.
