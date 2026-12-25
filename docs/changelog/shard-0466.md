# CHANGELOG shard — SEMULITH-XTASK-0116 … SEMULITH-XTASK-0116

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-XTASK-0116 (leaf XTASK.30) — The slowest check no longer reads the practice copies

One check ran three times for each commit and took five minutes each time. It searched the whole folder eleven times, build outputs and practice copies included, 2.8 million files, and then threw away what it had found there. Now it searches once and stays out of them: 0.6 seconds, with the same result.

