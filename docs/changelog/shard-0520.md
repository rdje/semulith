# CHANGELOG shard — SEMULITH-FE-0001 … SEMULITH-FE-0001

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-FE-0001 (leaf MCU-FE310.2 slice a) — The first device of a microcontroller: its clock generator

SiFive's FE310-G002, on the HiFive1 Rev B, is the first microcontroller that this project models. Its clock generator comes first: two
oscillators, a PLL that multiplies one of them, and the choice of what drives the processor. It has a written contract of 25 rules, a book
and a model, and 52 mistakes planted on purpose were all caught. No board uses it yet; the other devices and the processor follow.

