# Introduction

`tl16c550c-lab-v0` is Texas Instruments' **TL16C550C**, a serial port of the kind that boards and drivers call a 16550. It is
the serial console `uart0` of [`virtboard-lab-v0`](../../virtboard-lab-v0/src/introduction.md), and the port that
archogen's first machine and most Linux drivers expect (`docs/ARCHOGEN_INTEGRATION.md`).

The dossier, `profiles/tl16c550c-lab-v0/`, is the device's **contract**: eight byte-wide addresses, twelve registers, two FIFOs of 16
characters and 46 rules. Fourteen of the rules record something the data sheet leaves open, for a board to decide. The model is
`crates/semulith-board/src/tl16c550c.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** The unit has the status of the board that composes it.
