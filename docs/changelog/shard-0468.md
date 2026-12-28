# CHANGELOG shard — SEMULITH-P5-0037 … SEMULITH-P5-0037

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P5-0037 (leaf P5-BOARD.17 slice c3) — the network chip can ask the other side to wait

When its memory fills up, the chip now sends the standard "please pause" frame, and a "go on" frame when there is room again. It also obeys such a frame when one arrives. In the older half-duplex mode it keeps new frames out instead. The model used to refuse all three.

