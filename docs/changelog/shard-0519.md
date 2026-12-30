# CHANGELOG shard — SEMULITH-BC-0007 … SEMULITH-BC-0006

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-BC-0007 (leaf BOARD-COMPOSE.7 slice b) — A board that knows the date

`clockboard-lab-v0` has the serial port, the timers, the interrupt controller and the real-time clock of QEMU's `virt` machine, at the same addresses. It is put together from its
description. The board states the date on which it is switched on, so every run sees the same times, and the date lies 4 milliseconds before the low half of the clock runs over: the moment that
a program which reads the halves in the wrong order gets wrong. A reset leaves the clock going. `semulith board run program.elf --board clockboard-lab-v0` runs a program on it.

## SEMULITH-BC-0006 (leaf BOARD-COMPOSE.7 slice a) — A clock that knows the date

The real-time clock of QEMU's RISC-V machine has a dossier, a book and a model, `goldfish-rtc-lab-v0`. It counts nanoseconds since 1970 and has an alarm. The model never asks
the computer for the time: the board says at which date it is switched on, so a run can be repeated. The contract has 29 rules, and 51 mistakes planted on
purpose were all caught. No board uses it yet.

