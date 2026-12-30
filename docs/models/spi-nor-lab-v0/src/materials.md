# The materials bill

Everything `spi-nor-lab-v0` is built from: sections 4, 6 to 8 and 9.6 (pins, functions, status, instructions and times) of one data sheet, two sections of another, and the dossier's own documents.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned specifications

{{#include materials/pinned-specifications.md}}

### `WINBOND-W25Q128JV`

Winbond's data sheet of the W25Q128JV, revision F: how a command begins and ends (§8), the commands that read, program and erase (§8.2.6 to §8.2.18), the
status and the write enable latch (§7.1), the reset (§8.2.37) and the times (§9.6).

**Does not supply:** the size, the identification and the settings of the memory on the HiFive1 Rev B. That is an IS25LP032D by another maker, whose data sheet is requested (`REQ-FLASH-IS25LP032D`).

### `RP2040-DS`

The data sheet of the RP2040: the mode bits with which a memory of this kind goes on reading (§4.10.3), and how a microcontroller ends that (§2.8.1.2).

**Does not supply:** what a memory does with other mode bits. It speaks as the one who reads, and not as the memory.

## Encodings and references

A device has no instruction encodings, and this one is compared with no reference model. The two tables say so.

{{#include materials/encoding-tables.md}}

{{#include materials/reference-models.md}}

## The internal contracts

{{#include materials/internal-contracts.md}}

### `profile.sexp`

The unit's declaration: the 44 decisions, and the `device-model` vehicle from which every instruction-shaped
check derives that it does not apply.

**Does not supply:** an address. The memory hangs on a serial interface, and that decides where a program finds it.

### `state.sexp`

The bytes, whether writing is enabled, and the time until a write or a reset is over. It records what else a model has to hold, and what not.

**Does not supply:** what a memory holds that somebody has used before.

### `requirements.sexp`

The 44 rules, each with its place in the data sheet.

**Does not supply:** freedom to choose. A rule that is not marked `defined` is an open point that a board has to answer.

### `contract-obligations.sexp`

The same 44 rules as promises to a board: contract `spi-nor-v0`, version 0, each with a positive and a negative check.

**Does not supply:** a verdict. A board's definition uses these promises, and `BOARD-VERDICT` decides.

### `expectations/`

17 steps in 4 files, derived by hand from the data sheet.

**Does not supply:** a result. They say what the data sheet implies, and the model is held to them.
