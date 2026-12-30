# The materials bill

Everything `rp2040-uart-lab-v0` is built from: section 4.2 (UART) of one data sheet, Arm's manual of the block, and the dossier's own documents.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned specifications

{{#include materials/pinned-specifications.md}}

### `RP2040-DS`

Raspberry Pi's data sheet of the RP2040, section 4.2: the baud rate, the format of a character and its errors, the queues, the flow control, the requests to
the DMA controller, the interrupts, and 22 registers in all. Most of it is an excerpt of Arm's manual. Section 2.1 says how every
register of the chip is reached: four places for each block, and no notice of how wide an access is.

**Does not supply:** with which cycles the pulses come, what a write without room does, and the notes of Arm's manual about changes while the port works.

### `ARM-PL011-DDI0183G`

Arm's manual of the block, the PrimeCell UART (PL011), revision r1p5. The data sheet of the chip is an excerpt of it, and leaves out some notes that a model
needs: when a new divisor counts, how the transmit queue is emptied, that any write clears the errors, and that the time-out shows only with its mask.

**Does not supply:** what the chip connects. Its modem signals and its infrared mode are not supported on the RP2040.

## Encodings and references

A device has no instruction encodings, and this one is compared with no reference model. The two tables say so.

{{#include materials/encoding-tables.md}}

{{#include materials/reference-models.md}}

## The internal contracts

{{#include materials/internal-contracts.md}}

### `profile.sexp`

The unit's declaration: its registers, the 79 decisions, and the `device-model` vehicle from which every instruction-shaped
check derives that it does not apply.

**Does not supply:** an address. The chip's map gives the block its place.

### `state.sexp`

The controls, the two queues, the character that goes out and the one that comes in, the clock of the pulses, and the causes of an interrupt. It records what else a model has to hold, and what not.

**Does not supply:** a value after a reset where the data sheet gives none.

### `requirements.sexp`

The 79 rules, each with its place in the data sheet.

**Does not supply:** freedom to choose. A rule that is not marked `defined` is an open point that a board has to answer.

### `contract-obligations.sexp`

The same 79 rules as promises to a board: contract `rp2040-uart-v0`, version 0, each with a positive and a negative check.

**Does not supply:** a verdict. A board's definition uses these promises, and `BOARD-VERDICT` decides.

### `expectations/`

26 steps in 3 files, derived by hand from the data sheet.

**Does not supply:** a result. They say what the data sheet implies, and the model is held to them.
