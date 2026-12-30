# CHANGELOG shard — SEMULITH-RP-0018 … SEMULITH-RP-0018

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-RP-0018 (leaf MCU-RP2040.2 slice q) — Who comes first on the bus of the RP2040

In the microcontroller of the Raspberry Pi Pico two processors and a DMA controller share the memories. When two of them want the same one, an arbiter
decides. It has a model now, with the priorities that a program can set and the four counters that tell how often somebody had to wait. The contract has
24 rules, a book and a model, and 47 mistakes planted on purpose were all caught.

