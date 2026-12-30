# CHANGELOG shard — SEMULITH-FE-0008 … SEMULITH-ARM-0001

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-FE-0008 (leaf MCU-FE310.1 slice b) — A 32-bit processor: SiFive's E31

`e31-lab-v0` is the processor of the FE310 microcontroller: RV32IMAC, machine and user mode, protection of physical memory. It is a registered unit with a
dossier and a book, and `semulith run FILE.elf --profile e31-lab-v0` runs a 32-bit program on it. A second reading of the specification says what
30 guests must do in 1,882 steps. The engine, Sail and Spike do so, and each difference that remains is named with its reason.

## SEMULITH-ARM-0001 (tree ARM-ALL) — Every Arm processor, all families

The director wants Semulith to support all Arm processors, without exceptions. The new tree `ARM-ALL` has a leaf for each architecture, from the first ARM to
Armv9-A, with the order of the work. The book has a page, "Every Arm processor", that says for each family what is in work, what is planned and which manuals
are missing. Most of them came on the same day, on six requests of this project.

