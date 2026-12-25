# DOSSIER — `tl16c550c-lab-v0` (EXPERIMENTAL)

The third device unit: Texas Instruments' **TL16C550C**, the serial port that boards and drivers call a 16550.
[archogen](../../docs/ARCHOGEN_INTEGRATION.md)'s first machine has one, and so has QEMU's `virt`, the usual first machine
for Linux. Opened by `P5-BOARD.15` (`2026-12-24`, [`docs/tasks/P5-BOARD.md`](../../docs/tasks/P5-BOARD.md)).

> **Claim scope.** EXPERIMENTAL. This dossier is the device's contract, and its model is `crates/semulith-board/src/tl16c550c.rs`.
> [`virtboard-lab-v0`](../virtboard-lab-v0/DOSSIER.md) composes it. The expected register reads were derived from the data sheet before the
> model existed, and the model is held to them.

## The source

One data sheet, `SLLS177I` ([`sources.sexp`](sources.sexp)), 51 pages, from the document corpus. Its tables were read from the page
images: the text layer puts the rows of the reset table and of the interrupt table in another order, and prints LSR bit 1 as
"Bit 12". TI's terms allow use for developing with its products and prohibit other reproduction, so nothing of the sheet is
copied here beyond a few short attributed quotations.

## The register contract

Eight byte-wide addresses, twelve registers. The rules are in [`requirements.sexp`](requirements.sexp), and
[`contract-obligations.sexp`](contract-obligations.sexp) makes each a promise to a board (contract `tl16c550c-v0`, version 0).
What a program trips over:

- **One address, two or three registers.** A read and a write of address 0 reach different registers, and a set bit 7 of LCR turns
  addresses 0 and 1 into the divisor (`DLAB`).
- **Reads change state.** RBR gives a character away, LSR clears its errors, MSR clears its change bits, and IIR clears the
  transmitter interrupt, but only when it reports that one (`INTERRUPT-CLEAR`).
- **THRE means empty, not "room for one more".** With the FIFOs on, bit 5 of LSR says that all 16 places are free (`LSR-THRE`).
- **The transmitter interrupt also comes when it is enabled** while the transmitter is empty (`THRE-INTERRUPT`).
- **The loop-back joins the outputs to the inputs**, and drivers find the part that way (`LOOP`).

## What the data sheet leaves open

Sixteen records carry the mark `composition_disposition "required"`: a model has to do something there, so the board that
composes the part has to answer each with exactly one decision. `virtboard-lab-v0` has. The model alone makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `BUS` | how far apart the registers are in a memory map, and what an access wider than a byte does | counts three address lines, one byte each |
| `RESET-KEEPS` | what SCR, the divisor, RBR and THR hold after power-on | they hold 0 |
| `FCR-RESERVED`, `FCR-ERRORS` | a write of 1 to FCR bits 4 and 5; the errors LSR shows when the receiver FIFO is cleared | ignores the write and notes it; the errors stay until LSR is read |
| `RBR-EMPTY`, `RBR-UPPER` | a read with no character waiting; the bits above a short character | gives the last character again and notes it; the bits read 0 |
| `THR-FULL` | a write with no place free | loses the character and notes it |
| `LSR-WRITE`, `MSR-WRITE` | a write to a status register | ignores it and notes it |
| `TIMEOUT`, `THRE-DELAY` | the measure of a character time, on a board without a serial clock | the board says when a character time has passed; the time-out comes with the fourth, the transmitter interrupt at once |
| `TIMEOUT-ENABLE`, `TIMEOUT-TIE` | which bit of IER enables the time-out; which interrupt IIR names when data is available too | bit 0; the received data interrupt |
| `AUTOFLOW-NO-FIFO` | autoflow control with the FIFOs off | auto-CTS works, auto-RTS does not |
| `INPUTS` | what drives SIN and the four modem inputs | they rest inactive until the board drives them |
| `DIVISOR-ZERO` | a divisor of 0 | moves characters all the same, and notes each |

Two passages of the sheet contradict themselves, and the records say how they were read: LSR bit 7 (`LSR-FIFO-ERROR`), and the
"three least significant bits" of IIR, which are four (`IIR`).

## State and scope

[`state.sexp`](state.sexp) lists the registers and the FIFOs, and asks what a model has to hold beside them: the error marks of
each character, the shift register's occupancy, and four marks that no register shows directly. The time a character takes, the
chip selects, the crystal and the DMA pins are out of scope: no register read can show them.

## The model

The model has no clock of its own and no pins that a register cannot show. Whoever composes it hands its baud generator the cycles
of the input clock, and says when a character time has passed, what arrives on the line, and how the modem inputs stand. It counts what a guest did and cannot see: a character written with no place
free, a read with none waiting, a write to a status register.

A character crosses the line with every level that its sender's format gives it: the start bit, 5 to 8 data bits, the parity bit and
the stop bits. The part reads it in its own format and finds the errors itself.

The baud generator divides the input clock by the divisor. A load of either latch begins its count anew, so a new rate holds at once,
and in the middle of a character too.

Each of the 46 records reads `implemented`. A reader who did not write the model then found five rules that it breaks all the same, two of
them in sight of a program: the transmitter interrupt has no delay, and the time-out can come a character time early (`P5-BOARD.22`).

Each of the 46 rules has two checks: the model passes an examination, and a port that breaks this one rule fails the same
examination. Writing the model found one error here: the FIFO expectations had not selected 8 data bits, and after a reset the
part receives 5. The step now says so; no expected value changed.

## Status

Its book is [`docs/models/tl16c550c-lab-v0/`](../../docs/models/tl16c550c-lab-v0/src/introduction.md).

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 46 rules: 30 the sheet states and leaves alone, 16 that a board has to answer |
| `contract-obligations.sexp` | the same 46 as promises, each with a positive and a negative check in `crates/semulith-board/src/tl16c550c/checks.rs` |
| `expectations/` | 14 steps in four files: reset, the receiver FIFO, the transmitter interrupt, the loop-back |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
