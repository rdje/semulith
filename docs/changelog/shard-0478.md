# CHANGELOG shard — SEMULITH-P4-0452 … SEMULITH-P4-0452

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P4-0452 (leaf P4-SYSTEM.26 slice b) — a board can interrupt the processor

Until now nothing outside the processor could interrupt it, and it kept its own time. A board can now hand it interrupt signals and the time of its own clock between two instructions. The rules are version 6 of the processor's contract, each with tests, and a processor that no board drives behaves exactly as before. This is what the next board's timer needs, and later an operating system's clock tick.

