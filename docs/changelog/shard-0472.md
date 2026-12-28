# CHANGELOG shard — SEMULITH-P5-0041 … SEMULITH-P5-0041

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P5-0041 (leaf P5-BOARD.19 slice b) — the command that runs a program on the board tells the truth in rare cases too

The second reader also tried the command itself. A program that had finished could be called "still running", one that was still going could be called finished, and a crash report could name the wrong error. All three now follow the processor's own rules. The command also refuses files it used to run wrongly, says what was never sent or read, and no longer breaks when the reader of its output leaves. The board's description for other tools no longer offers traces and snapshots, which a run on the board does not have.

