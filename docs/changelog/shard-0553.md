# CHANGELOG shard — SEMULITH-RP-0024 … SEMULITH-RP-0024

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-RP-0024 (leaf MCU-RP2040.2 slice s) — A computer can talk to the RP2040's USB controller

The Raspberry Pi Pico is plugged into a computer with a USB cable, and most of its programs speak through that cable. The controller behind the connector has
a model now, as a device: it answers each packet of a computer with what a program has put in the memory that both share. The contract has 94 rules, a
book and a model, and 314 mistakes planted on purpose were all caught. The standard of the bus is its second source.

