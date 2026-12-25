# CHANGELOG shard — SEMULITH-XTASK-0115 … SEMULITH-XTASK-0115

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-XTASK-0115 (leaf XTASK.29) — a check that finds its text can no longer say it did not

One of the commit gate's checks refused twice this morning, although the text it looked for stood in its own output. The cause is a shell habit: `printf … | grep -q`. When `grep` finds the
text it leaves, and if the computer is busy the writer is still writing and gets killed, which counts as a failure. Paused on purpose, the pipe missed the text 50 times out of 50.
All 28 places that asked this way now read the text without a pipe, and a test refuses new ones.

