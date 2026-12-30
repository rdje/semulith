# CHANGELOG shard — SEMULITH-RP-0007 … SEMULITH-RP-0007

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-RP-0007 (leaf MCU-RP2040.2 slice f) — The block that both processors of the RP2040 share

The chip of the Raspberry Pi Pico has two processors, and a block that both reach in one cycle. It has a model now. The two talk to each other
through its mailboxes and take turns with its 32 locks, a program sets and reads the pins with it, and it divides, which the processors
themselves cannot. The contract has 60 rules, a book and a model, and 148 mistakes planted on purpose were all caught.

The data sheet prints what nine programs give for the small calculators in this block. The model gives the same 97 numbers. No board uses the
block yet.

