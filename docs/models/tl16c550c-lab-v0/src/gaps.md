# What the materials do not contain

## What the data sheet leaves open

Sixteen rules are open points, and the dossier's `DOSSIER.md` lists each with what the model does. The board that composes the part has to answer
each with exactly one decision, or `BOARD-VERDICT` refuses it by name. On
[`virtboard-lab-v0`](../../virtboard-lab-v0/src/the-verdict.md) four decisions answer them: `D-VIRT-UART-SILENCES` twelve,
`D-VIRT-UART-WIRE` two, `D-VIRT-ACCESS-POLICY` and `D-VIRT-RESET` one each. They describe that board, not the part.

Two passages of the sheet contradict themselves. The records `LSR-FIFO-ERROR` and `IIR` say how each was read.

## What the model does not have

- **A line out of step.** Each character begins with its own start bit. A sender whose characters are longer than the part's format is heard as
  one character with an error, or without one, and not as the start of a second. The part's way back into step after a framing error is not modelled.
- **A rate made from the divisor.** The model holds the divisor. How long a character takes is the board's decision.
- **An interrupt that reaches a processor.** The part has its interrupt output, but the board has no interrupt controller, so the pin is
  unconnected and drivers poll.
- **A second source.** QEMU has a model of a 16550. Nothing here was compared with it, and agreement with it would not
  prove a reading of the sheet.

## What the unit never owed

Instruction encodings, a corpus of guest programs, and the line itself: characters arrive from the board's recording, and leave to the console.
