# Introduction

`virtboard-lab-v0` is the project's second **board**: one hart of `rv64gc-lab-v0`, 128 MiB of RAM, and three devices, a
[16550 serial port](../../tl16c550c-lab-v0/src/introduction.md), a [timer block](../../sifive-clint-lab-v0/src/introduction.md) and a
[test device](../../sifive-test-lab-v0/src/introduction.md). It has no interrupt controller, network or storage.

Two things are new beside the [first board](../../netboard-lab-v0/src/introduction.md). It has a clock of its own, so a program can sleep and be
woken by a timer. And a program can say that it has finished, and whether it passed.

It was made for archogen (`docs/ARCHOGEN_INTEGRATION.md`), whose first machine is described from QEMU's RISC-V `virt` machine. So the
addresses are that machine's. It is not that machine: `DOSSIER.md` has a table of the differences.

The definition is `profiles/virtboard-lab-v0/board.sexp`. It pins versions, not names: the processor by unit, version and dossier digest, and
each device by its material, revision and digest.

> **Status: experimental.** The board has no release decision of its own, and its processor's version 3 is in preparation. The gate's report says what is open. A
> composition can never outrank its processor.
