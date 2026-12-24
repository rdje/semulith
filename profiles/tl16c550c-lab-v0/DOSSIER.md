# DOSSIER — `tl16c550c-lab-v0` (EXPERIMENTAL)

The third device unit: Texas Instruments' **TL16C550C**, the serial port that boards and drivers call a 16550.
[archogen](../../docs/ARCHOGEN_INTEGRATION.md)'s first machine has one, and so has QEMU's `virt`, the usual first machine
for Linux. Opened by `P5-BOARD.15` (`2026-12-24`, [`docs/tasks/P5-BOARD.md`](../../docs/tasks/P5-BOARD.md)).

> **Claim scope.** EXPERIMENTAL. This dossier is the device's contract. No model of it exists yet and no board composes it, so
> every requirement reads `planned`. The expected register reads were derived from the data sheet first, and the model will be
> judged by them.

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
composes the part has to answer each with exactly one decision.

| Record | What is open |
| --- | --- |
| `BUS` | how far apart the registers are in a memory map, and what an access wider than a byte does |
| `RESET-KEEPS` | what SCR, the divisor, RBR and THR hold after power-on |
| `FCR-RESERVED`, `FCR-ERRORS` | a write of 1 to FCR bits 4 and 5; the errors LSR shows when the receiver FIFO is cleared |
| `RBR-EMPTY`, `RBR-UPPER` | a read with no character waiting; the bits above a short character |
| `THR-FULL` | a write with no place free |
| `LSR-WRITE`, `MSR-WRITE` | a write to a status register |
| `TIMEOUT`, `THRE-DELAY` | the measure of a character time, on a board without a serial clock |
| `TIMEOUT-ENABLE`, `TIMEOUT-TIE` | which bit of IER enables the time-out; which interrupt IIR names when data is available too |
| `AUTOFLOW-NO-FIFO` | autoflow control with the FIFOs off |
| `INPUTS` | what drives SIN and the four modem inputs |
| `DIVISOR-ZERO` | a divisor of 0 |

Two passages of the sheet contradict themselves, and the records say how they were read: LSR bit 7 (`LSR-FIFO-ERROR`), and the
"three least significant bits" of IIR, which are four (`IIR`).

## State and scope

[`state.sexp`](state.sexp) lists the registers and the FIFOs, and asks what a model has to hold beside them: the error marks of
each character, the shift register's occupancy, and four marks that no register shows directly. The time a character takes, the
chip selects, the crystal and the DMA pins are out of scope: no register read can show them.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 46 rules: 30 the sheet states and leaves alone, 16 that a board has to answer |
| `contract-obligations.sexp` | the same 46 as promises, each with a positive and a negative check to build |
| `expectations/` | 14 steps in four files: reset, the receiver FIFO, the transmitter interrupt, the loop-back |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
