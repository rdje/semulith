# CHANGELOG shard — SEMULITH-ARM-0003 … SEMULITH-ARM-0003

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-ARM-0003 (leaf ARM-ALL.2 slice b) — The Cortex-M4 learns signal processing

A Cortex-M4 can add two pairs of halves or four pairs of bytes at once, multiply halves and add the products up, and stop a sum at the largest number.
Compilers and Arm's own library for signals use these instructions. The engine now has all 69 of them. On a Cortex-M3 they are undefined, as they should be.

A second reading of the manual, written on its own, agrees on every one. Random programs gave the same registers and flags as QEMU's Cortex-M4 at each of
10,380,639 states. 2,731 changes were made to the new lines one at a time, and the tests noticed each one that changes what the processor does.

