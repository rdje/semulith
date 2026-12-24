# What the materials do not contain

A materials bill that lists only what things provide is how a project comes to believe
it has information it never acquired. This chapter is the bill's other half: the gaps,
each with its owner.

## The datasheet's own silences

Six requirements record what FU540-C000 v1p5 §13 does **not** say — Reserved-bit
behaviour, the X-marked reset values, the FIFOs' reset state, off-map and non-32-bit
access effects, and the watermark mode (`REQ-D-UART-WM-MODE`: §13.8 gives each watermark
bit a strict-inequality *raised* condition and a strict-inequality *cleared* condition,
and never says whether the bit is a pure level of occupancy or holds between them — the
`==` boundary and any pre-first-condition value are undetermined). These are not bugs in
the dossier; they are the dossier being honest about the source. A model still has to do
something there, so the board that composes the device decides each one by name
(`D-BOARD-UART-SILENCES`, `D-BOARD-ACCESS-POLICY`), and BOARD-VERDICT refuses a board that
leaves one open. Those answers describe this board, not the part.

## The deferred and the absent, with their owners

- **The wire's timing** — not modelled, and declared: nothing relates the serial clock to the
  hart's steps, so characters move when the guest polls (`D-BOARD-UART-WIRE`). `div` and `nstop`
  are kept and read back, and change nothing else; a divide ratio under 16 with the receiver on, which
  §13.9 rules out, is noted for the harness.
- **What happens when a character arrives at a full receive FIFO** — §13 does not say, and this
  board never does it: the recorded input waits for room.
- ~~**Firmware probes**~~ **landed** (`P5-BOARD.5` d): `serial` and `refusals`, in
  `profiles/netboard-lab-v0/probes/`, each measured against values derived before it ran.
- **A second, independent source for the watermark mode** — absent: QEMU's sifive_uart
  computes the bits combinationally, an independent reading but not a *source*; the
  dossier records the gap rather than adopting the reading.
- **The 16550 register contract** — not a gap but a measured negative: the label was
  false against the pinned artifact (`D-BOARD-UART-KIND`), corrected wherever recorded.

## What the unit never owed

Instruction encodings, a guest corpus, an interaction matrix (the `device-model`
declaration derives those gates' applicability — the matrix attaches with the probe
corpus, `P5-BOARD.5`), and the serial wire itself: RX arrives from the board's recorded
input, TX leaves to the host console, and a live socket stays laboratory play at the
`Environment` boundary.
