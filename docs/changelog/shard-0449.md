# CHANGELOG shard — SEMULITH-P5-0026 … SEMULITH-P5-0026

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P5-0026 (leaf P5-BOARD.13 slice c2b) — the board runs on the project's real processor contract

The network board was defined on the first, small processor. It is now defined on `rv64gc-lab-v0` version 2, the processor meant to boot an operating system: it has privilege levels, page tables, atomics, floating point and its own clock and timer interrupt. Each of that processor's ten assumptions is answered by one named part of the board. The serial console, the network chip and the memory map are the same. No program runs on the board yet, and the board counts as accepted only when the processor's version 2 is.

