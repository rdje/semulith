# CHANGELOG shard — SEMULITH-RP-0017 … SEMULITH-RP-0017

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-RP-0017 (leaf MCU-RP2040.2 slice p) — What an RP2040 says of itself, and its last switches

A program asks the microcontroller of the Raspberry Pi Pico which revision it is, to know which of its errors it has to work around. That register has a model
now, with two other small blocks: they choose the interrupts that cannot be masked, and switch off memories that are not needed. The contract has 25
rules, a book and a model, and 51 mistakes planted on purpose were all caught.

