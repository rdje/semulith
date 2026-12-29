# CHANGELOG shard — SEMULITH-P6-0009 … SEMULITH-P6-0009

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P6-0009 (leaf P6-LINUX.4 slice c) — A Linux run can be put on record

One command now takes a commit, boots Linux twice from it, and writes a short record if both boots pass and give the same bytes. The record names everything the run depended on by its hash. If one of these things changes later, the record no longer counts, and the project says so.

