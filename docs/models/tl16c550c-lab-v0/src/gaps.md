# What the materials do not contain

## What the data sheet leaves open

Fourteen rules are open points, and the dossier's `DOSSIER.md` lists each with what the model does. The board that composes the part has to answer
each with exactly one decision, or `BOARD-VERDICT` refuses it by name. On
[`virtboard-lab-v0`](../../virtboard-lab-v0/src/the-verdict.md) four decisions answer them: `D-VIRT-UART-SILENCES` ten,
`D-VIRT-UART-WIRE` two, `D-VIRT-ACCESS-POLICY` and `D-VIRT-RESET` one each. They describe that board, not the part.

Two passages of the sheet contradict themselves. The records `LSR-FIFO-ERROR` and `IIR` say how each was read.

## What the model does not have

- **Times inside the sheet's limits.** Where §5.11 gives a range the model takes one value: a start bit comes 16 periods of BAUDOUT after the
  write (8 to 24 are allowed), and the transmitter interrupt 8 periods after the start bit (8 to 10).
- **Two clocks.** RCLK is joined to BAUDOUT, as on most boards, so both directions have one speed. Noise and a sender with a slightly
  different speed are not modelled, though the receiver samples each bit in its middle and would hear them.
- **A format changed in the middle of a character.** The sheet does not say what happens. The character that has begun keeps its format.
- **A crystal.** The part counts the cycles of its input clock. How fast that clock is, a board says.
- **An interrupt that reaches a processor.** The part has its interrupt output, but the board has no interrupt controller, so the pin is
  unconnected and drivers poll.
- **A second source.** QEMU has a model of a 16550. Nothing here was compared with it, and agreement with it would not
  prove a reading of the sheet.

## What the unit never owed

Instruction encodings, a corpus of guest programs, and the line itself: characters arrive from the board's recording, and leave to the console.
