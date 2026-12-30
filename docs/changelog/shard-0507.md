# CHANGELOG shard — SEMULITH-P7-0011 … SEMULITH-P7-0011

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P7-0011 (leaf P7-COMPUTER.4 slice a) — The part that a disk and a network card have in common

A network card of the VIRTIO family has the same registers as our disk. We moved that part out of the disk's model, so that both devices use one and the same. On the way we found that no test would have noticed a wrong register number behind a right name. Now one does.

