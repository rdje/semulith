# CHANGELOG shard — SEMULITH-XTASK-0119 … SEMULITH-P6-0003

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-XTASK-0119 (leaf XTASK.26) — A check no longer counts what a busy host adds

One control of the commit gate plants a fault in the program that collects reference runs, and expects one test to fail. On a busy host the same fault made other tests fail as well, so a good commit was refused. That fault is now judged by its own test alone, which imitates the host.

## SEMULITH-P6-0003 (leaf P6-LINUX.6) — Linux reboots on the modelled board

A program that asks its board for a reset can now get one: the board and the processor start cold, and the program is loaded again. In the recorded session Linux reboots from its shell, boots a second time, passes the same checks and powers off.

