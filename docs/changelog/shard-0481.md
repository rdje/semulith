# CHANGELOG shard — SEMULITH-P5-0049 … SEMULITH-P5-0049

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P5-0049 (leaf P5-BOARD.15 slice h) — the console is shown while the program runs, and Linux was tried

`semulith board run` printed a program's text only at its end. It now prints it as it comes, which a run of several minutes needs. That run was Linux: in a trial, an unmodified kernel started on the second board, ran a script as its first process and switched the board off. It needs one more register in the processor, which comes next. A trial is not yet the project's Linux milestone.

