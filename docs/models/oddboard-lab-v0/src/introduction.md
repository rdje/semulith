# Introduction

`oddboard-lab-v0` is a **board** that is unlike QEMU's RISC-V `virt` machine on purpose. It has one hart of `rv64gc-lab-v0`, 127 MiB of RAM in two parts, and
four devices that the other boards have too: a [16550 serial port](../../tl16c550c-lab-v0/src/introduction.md), a
[timer block](../../sifive-clint-lab-v0/src/introduction.md), an [interrupt controller](../../riscv-plic-lab-v0/src/introduction.md) and a
[test device](../../sifive-test-lab-v0/src/introduction.md).

Nobody builds such a board. It is a test for software. An operating system that has only ever run on `virt` can count on many things without anybody
noticing: that memory is zero, that the first context of the interrupt controller is machine mode, that a timer's interrupt is gone as soon as its
handler has set the next time. None of that is promised, and none of it holds here. archogen, which generates operating systems, asked for such a board
(`docs/ARCHOGEN_INTEGRATION.md`).

It is also the first board without a model of its own. The [second](../../virtboard-lab-v0/src/introduction.md) and the
[third](../../computer-lab-v0/src/introduction.md) board were each written by hand. This one is only a description, `profiles/oddboard-lab-v0/board.sexp`,
and the machine is [put together from it](methodology.md).

`DOSSIER.md` beside the definition lists each difference with its number.

> **Status: experimental.** A test holds the machine to each number of the dossier. The board has no firmware probes of its own yet, no gate has judged it, and
> no decision releases it.
