# CHANGELOG shard — SEMULITH-P5-0024 … SEMULITH-P5-0024

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P5-0024 (leaf P5-BOARD.13 slice c1) — the composition tools read a versioned contract

A processor with a versioned contract keeps every rule it ever declared, and the board tools read them all. They now take the rules in force, follow a replaced rule to its successor, and read a rule that only the base processor holds from there. Two units may describe the same manual in their own words. The board check no longer asks the processor's rules to answer its own assumptions; the board's claims do. The three composition tools' own tests, which no gate ran, now run in BOARD-GEN. The board itself does not move yet.

