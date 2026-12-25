# CHANGELOG shard — SEMULITH-P5-0035 … SEMULITH-P5-0035

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P5-0035 (leaf P5-BOARD.17 slice c1) — the network chip can send a frame to itself

A driver often starts with a self-test: it asks the network chip to return what it sends, and compares. The model used to refuse that. It now does it both ways the chip offers, and nothing reaches the wire meanwhile. A fourth small program runs such a test on the board, and passes.

