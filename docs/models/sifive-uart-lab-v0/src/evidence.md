# The evidence shape: expectations, then a model

A device's evidence cannot be a per-step instruction trace — there are no instructions.
This unit's evidence shape is the one its `vehicle` block declares: `(comparison
register-expectations)`.

**What exists today** is the corpus of datasheet-derived register-read expectations under
`profiles/sifive-uart-lab-v0/expectations/`: three documents, each step carrying its
derivation and its §13 locator, recorded on 2026-10-02, before any implementation existed. They are
predictions an implementation must reproduce — the cold-reset register values, the TX
FIFO's full flag at the 8-entry boundary and its ignore-while-full rule, the RX
dequeue order and the empty flag — and, just as load-bearing, the places they refuse to
predict: the X-marked resets and the watermark `==` boundary carry the empty
`(writes)` marker with the reason, because an expectation that pins what the datasheet
leaves undetermined is a fabricated fact.

**What consumes them** is the model's own test suite (`crates/semulith-board/src/uart/tests.rs`,
`cargo test -p semulith-board`). It reads the values out of the three documents, so no value is
copied, and it compares a register only on the bits a step pins. The steps that pin nothing are
checked to stay that way. The remaining tests hold the model to the board's own two decisions:
`D-BOARD-UART-WIRE` (one character moves each way after a polling read, so a driver that ignores
`full` loses characters) and `D-BOARD-UART-SILENCES` (what the model does where the manual is
silent). The suite was itself tried: each of 37 defects planted in the model, one at a time,
fails at least one test.

The firmware probes (`P5-BOARD.5`) come next, once a machine composes the model with the
processor: they exercise the real accesses. The interaction matrix attaches with the probe
corpus, by the same declaration that derived its absence here.

**What this unit's evidence never is:** a reference implementation's output adopted as
truth. QEMU's sifive_uart exists and reads §13.8 combinationally — an independent
*reading*, cited in the dossier as exactly that, and never a source. A reference that
shares an ancestor with the claim is not a second opinion
(`docs/EVIDENCE_AND_GATES.md`).
