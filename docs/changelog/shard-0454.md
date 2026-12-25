# CHANGELOG shard — SEMULITH-XTASK-0113 … SEMULITH-XTASK-0113

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-XTASK-0113 (leaf XTASK.27) — the commit checks run side by side

Every commit runs 45 checks. They used to run side by side, but each check that moved to Rust joined a queue, because two of them could not use cargo at once, and in the end all 45 stood in it. The gate now builds the tool once and gives every check its own way to it, so they run side by side again. Measured on a busy machine: 2,778 seconds of checking in 1,254. The longest single check now sets the time, and is the next thing to shorten. No check was removed or weakened, and the messages are the same, in the same order.

