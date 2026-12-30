# CHANGELOG shard — SEMULITH-P7-0019 … SEMULITH-P7-0018

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P7-0019 (leaf P7-COMPUTER.6 slice b) — A run can stop and go on later

You can now stop a run at any step, save it to a file, and go on later as if nothing had happened. That makes it easy to start Linux once and try many things from the same point. Files that are damaged or belong to something else are refused, with the reason.

## SEMULITH-P7-0018 (leaf P7-COMPUTER.6 slice a) — The whole state of a machine can be saved and put back

Everything our second and third machines are doing at a given moment can now be saved and put back. We tested it by stopping each firmware probe after every single step, moving it to another machine, and going on. Nothing changed.

