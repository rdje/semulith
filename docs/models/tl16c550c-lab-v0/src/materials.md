# The materials bill

Everything `tl16c550c-lab-v0` is built from: one data sheet, and the dossier's own documents.

The tables are generated: `scripts/gen_model_book.py` reads the pinned dossier, and the `MATERIALS-BILL` doctrine
builds them again at every commit and refuses a difference. The text around them is written by hand, and each
material says what it does **not** supply.

## The pinned specification

{{#include materials/pinned-specifications.md}}

### `TI-TL16C550C`

TI's data sheet `SLLS177I`, 51 pages, from the document corpus. It supplies the whole register contract: the register map
(Tables 7-1 and 7-3), what a reset does (Table 7-2), the FIFOs and their trigger levels, the four interrupt levels and what
clears each (Table 7-5), the line and modem registers, the loop-back, autoflow control and the divisor.

The tables were read from the page images. The text layer puts the rows of two tables in another order, and prints LSR bit 1
as "Bit 12". TI's terms allow use for developing with its products and prohibit other reproduction, so the dossier states the
facts in its own words, with a few short quotations.

**Does not supply:** how far apart the registers are in a memory map, what a read of an empty receiver returns, what a write to a full
transmitter does, what the registers hold after power-on when a reset leaves them alone, or which enable bit the time-out has.
It also says nothing of the UARTs that other makers call 16550-compatible: a machine that names an `ns16550a` is described by
its own document.

## Encodings and references

A device has no instruction encodings, and this one is compared with no reference model. The two tables say so.

{{#include materials/encoding-tables.md}}

{{#include materials/reference-models.md}}

## The internal contracts

{{#include materials/internal-contracts.md}}

### `profile.sexp`

The unit's declaration: all twelve registers of Table 7-3 in scope, the 46 decisions, and the `device-model` vehicle from which
every instruction-shaped check derives that it does not apply.

**Does not supply:** the pins that no register shows. The chip selects, the crystal and the DMA signals are out of scope, and named there.

### `state.sexp`

The registers and the two FIFOs, and the answer to a question: what must a model hold beside them so that every read comes out
right? The error marks of each character, what is in each shift register and how far it has come, and the marks and counts that no register shows directly.

**Does not supply:** a value for SCR, the divisor, RBR or THR after power-on. The sheet gives none, and the records say so.

### `requirements.sexp`

The 46 rules, each with its place in the data sheet.

**Does not supply:** freedom to choose. A rule marked `unspecified` is an open point that a board has to answer, not one the model may fill in silently.

### `contract-obligations.sexp`

The same 46 rules as promises to a board: contract `tl16c550c-v0`, version 0, each with a positive and a negative check.

**Does not supply:** a verdict. The board's `satisfies` and `answers` entries use these promises, and `BOARD-VERDICT` decides.

### `expectations/`

Fourteen steps in four files (reset, the receiver FIFO, the transmitter interrupt, the loop-back), derived from the sheet before
the model existed.

**Does not supply:** a result. They are predictions, and the model is held to them.
