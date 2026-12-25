# CHANGELOG shard — SEMULITH-P5-0036 … SEMULITH-P5-0036

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P5-0036 (leaf P5-BOARD.17 slice c2) — a program can switch the network port off and on

A driver switches off the part of the chip that drives the cable when an interface goes down. The model used to refuse that. Now the link goes down, packets wait, and a chip reset tried meanwhile reports a time-out, as the manual says. Switched on again, the link is back. The chip's built-in collision test works too.

