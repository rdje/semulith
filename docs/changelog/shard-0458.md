# CHANGELOG shard — SEMULITH-XTASK-0114 … SEMULITH-XTASK-0114

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-XTASK-0114 (leaf XTASK.28) — the commit checks stop re-reading the same files

Every commit runs 1,583 checks of the evidence tools. A third of them read the processor's definition again for each small test. Fourteen of those programs now keep it in memory while its files are unchanged. All 522 of their runs give the same answers as before, for about half the computing time.

