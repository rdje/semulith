# CHANGELOG shard — SEMULITH-P5-0038 … SEMULITH-XTASK-0117

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P5-0038 (leaf P5-BOARD.17 slice c4) — the network chip can sleep, and wakes for the right frame

A program can now put the network chip to sleep. It then answers almost nothing, until it is woken by a write, by a frame the program described beforehand, by a "magic packet", or by a signal on the cable. This was the last function the model lacked, so no program is stopped for asking any more. One detail is missing from the manual, and the board says which choice it made.

## SEMULITH-XTASK-0117 (leaf XTASK.31) — A commit's quick checks run side by side

Before each commit 31 quick commands run. Most of them only read the project, yet they waited for each other. Now they run several at a time, and the report says the same, in the same order: 383 and 480 s before, 213 and 317 s after.

