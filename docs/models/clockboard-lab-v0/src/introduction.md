# Introduction

`clockboard-lab-v0` is a **board** that knows what day it is. It has one hart of `rv64gc-lab-v0`, 128 MiB of RAM, and five devices at the addresses of
QEMU's RISC-V `virt` machine: a [16550 serial port](../../tl16c550c-lab-v0/src/introduction.md), a
[timer block](../../sifive-clint-lab-v0/src/introduction.md), an [interrupt controller](../../riscv-plic-lab-v0/src/introduction.md), a
[test device](../../sifive-test-lab-v0/src/introduction.md) and a [real-time clock](../../goldfish-rtc-lab-v0/src/introduction.md).

It is for software that reads the date or sets an alarm. archogen, which generates operating systems, asked for it
(`docs/ARCHOGEN_INTEGRATION.md`).

The date at which the board is switched on is part of its definition. So a program sees the same times in every run, and a failure can be looked at again. The date was
chosen, too. The clock has 64 bits and is read in two halves, and a program that reads them in the wrong order works nearly always. On this board the
low half runs over after 4 milliseconds, so such a mistake shows at the start of a run.

Like [`oddboard-lab-v0`](../../oddboard-lab-v0/src/introduction.md) it has no model of its own. It is a description, `profiles/clockboard-lab-v0/board.sexp`, and the
machine is [put together from it](methodology.md).

> **Status: experimental.** A test holds the machine to each number of the dossier. The board has no firmware probes of its own yet, no gate has judged it, and
> no decision releases it.
