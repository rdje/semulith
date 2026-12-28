# CHANGELOG shard — SEMULITH-P5-0045 … SEMULITH-P5-0045

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P5-0045 (leaf P5-BOARD.15 slice c) — the next board has a timer

Operating systems need a timer that interrupts them. The next board's timer now has a written contract and a working model: a counter, a time at which each processor wants to be woken, and a bit by which one processor can call another. All 18 rules are tested on the model and on a deliberately broken one. The processor cannot receive these interrupts yet; that comes with its next version.

