# CHANGELOG shard — SEMULITH-P5-0040 … SEMULITH-P5-0040

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P5-0040 (leaf P5-BOARD.19 slice a) — a second reader found seven errors in the network chip, now repaired

Somebody who had not written the model read it against the chip's manual. It differed in seven rare settings: for example, a program that forced a slower speed was told that nothing had changed, and a wake-up signal for another machine could wake this one. No test had noticed, because the tests were written from the same misreading. Each point now has a test of its own, and what the manual leaves unclear is written down as this board's choice.

