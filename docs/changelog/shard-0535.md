# CHANGELOG shard — SEMULITH-RP-0002 … SEMULITH-RP-0002

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-RP-0002 (leaf MCU-RP2040.2 slice a) — The first device of the RP2040: its reset controller

The microcontroller of the Raspberry Pi Pico gets its first device. The reset controller holds 25 parts of the chip after a power-up, and a
program lets go what it needs. What all devices of the chip share came with it: each register can be written, toggled, set and cleared bit by
bit. The contract has 17 rules, a book and a model, and 60 mistakes planted on purpose were all caught. No board uses it yet.

