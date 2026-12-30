# CHANGELOG shard — SEMULITH-RP-0014 … SEMULITH-RP-0014

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-RP-0014 (leaf MCU-RP2040.2 slice m) — The cache of the RP2040's flash memory

A program of the Raspberry Pi Pico runs from a memory that sends a few bits at a time. Between it and the processors is a cache of 16 KiB, and that has a
model now: which words it has, how long the bus waits for the others, and what a program sees that forgets to empty it after writing the flash memory. The
contract has 68 rules, a book and a model, and 115 mistakes planted on purpose were all caught.

An example of the data sheet reads one word four times and says what two counters show each time. The model shows the same. No board uses it yet.

