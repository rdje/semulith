# The materials bill

Everything `rp2040-usb-lab-v0` is built from: section 4.1 (USB) of one data sheet, the standard of the bus, and the dossier's own documents.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned specifications

{{#include materials/pinned-specifications.md}}

### `RP2040-DS`

Raspberry Pi's data sheet of the RP2040, section 4.1: the memory that the controller shares with a program, what it does with each packet, the signals of
the supply, the interrupts, and 38 registers. Appendix B lists its known errors. Section 2.1 says how every
register of the chip is reached: four places for each block, and no notice of how wide an access is.

**Does not supply:** what a device has to answer by the standard of the bus, any time beside that of a bit, what the values of LINE_STATE stand for, and what a bus reset changes.

### `USB-2.0`

The standard of the Universal Serial Bus, revision 2.0. The data sheet of the chip leaves to it what a device answers to data of the wrong kind, how long it
waits for an acknowledgement, and the signals for a reset, for a bus that sleeps and for one that is woken.

**Does not supply:** anything about this chip. Where it allows a range of times, the model takes one of them, and a rule says which.

## Encodings and references

A device has no instruction encodings, and this one is compared with no reference model. The two tables say so.

{{#include materials/encoding-tables.md}}

{{#include materials/reference-models.md}}

## The internal contracts

{{#include materials/internal-contracts.md}}

### `profile.sexp`

The unit's declaration: its registers, the 94 decisions, and the `device-model` vehicle from which every instruction-shaped
check derives that it does not apply.

**Does not supply:** an address. The chip's map gives the block its place.

### `state.sexp`

The controls, the memory of 4096 bytes, how far the device is with its host, what has happened, and the packet that is on the wires. It records what else a model has to hold, and what not.

**Does not supply:** a value after a reset where the data sheet gives none.

### `requirements.sexp`

The 94 rules, each with its place in the data sheet.

**Does not supply:** freedom to choose. A rule that is not marked `defined` is an open point that a board has to answer.

### `contract-obligations.sexp`

The same 94 rules as promises to a board: contract `rp2040-usb-v0`, version 0, each with a positive and a negative check.

**Does not supply:** a verdict. A board's definition uses these promises, and `BOARD-VERDICT` decides.

### `expectations/`

23 steps in 3 files, derived by hand from the data sheet.

**Does not supply:** a result. They say what the data sheet implies, and the model is held to them.
