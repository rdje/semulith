# CHANGELOG shard — SEMULITH-FE-0006 … SEMULITH-FE-0006

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-FE-0006 (leaf MCU-FE310.2 slice f) — A memory that a program can write only once

The sixth device of the FE310-G002 is a memory of 8 KiB whose bits can be turned from 0 to 1 and never back. The model follows the manual's nine
steps strictly: a pulse that is too short, too early or has a wrong voltage programs nothing, so that a mistake is noticed here and not on a
chip. The contract has 28 rules, and 70 mistakes planted on purpose were all caught. No board uses it yet.

