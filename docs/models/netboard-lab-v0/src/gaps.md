# What the materials do not contain

A materials bill that lists only what things provide is how a project comes to believe
it has information it never acquired. This chapter is the bill's other half.

## The absences that are the design

Timer devices and interrupt controllers are **absent**, declared as data in
`board.sexp` with the obligations the absences satisfy — they are not missing features
(`D-BOARD-NO-TIMER-IRQ`): the CPU contract admits an interrupt from outside the hart since its version 6, and this board uses none: the
hart's own clock and timer interrupt need no device. Both devices' interrupt lines are
unconnected *and declared so*; drivers poll. The NIC's MMIO-readable counters (FREE_RUN,
GPT_CNT) are frozen by the composition (`D-BOARD-NIC-TIME-FROZEN`), never wired to wall-clock and
not to the hart's clock either: a declared limit of the board.

A guest also has no way to report that it finished: a run ends when nothing more can happen on the
board, when no handler runs, or at its step budget. Nor does a run on the board give a trace or a
snapshot: the runner has both for the processor alone. The board with a CLINT and a test device is `P5-BOARD.15`.

## The pending verdicts, with their owners

- ~~**The composition verdict** — `P5-BOARD.4`~~ **landed** (`2026-10-02`): **ACCEPTED** —
  every CPU assumption matched to a named board/device guarantee, re-decided on every
  commit by the BOARD-VERDICT doctrine ([The composition verdict](the-verdict.md)). The
  board is a *checked* platform; its processor's version 3 is in preparation.
- ~~**The strap values**~~ **landed** with the verdict: D32 tied high (32-bit native
  mode), SPEED_SEL at its internal pull-up (`D-BOARD-NIC-STRAPS`).
- ~~**The firmware probes**~~ **landed** (`P5-BOARD.5`, 2026-12-24): four small programs find the
  devices and use them, and a failure has a class and an owner — never an unattributed
  "emulator bug" ([The firmware probes](the-probes.md)).
- ~~**The capability manifest**~~ **landed** (`P5-BOARD.6`): the derived, never handwritten export
  for archogen's compatibility checker.

## What the board never owed

Its own specification (a board composes pinned units), an encoding space (the
processor's encodings, pinned by digest), reference models of its own, and — by
contract, again — any live network surface inside an evidence claim.
