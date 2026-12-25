# CHANGELOG shard — SEMULITH-P5-0029 … SEMULITH-P5-0029

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P5-0029 (leaf P5-BOARD.5 slice c) — the board's network chip has a model

The network board now answers everywhere. A program can configure the network chip, send frames and receive recorded ones; the test program sends back every frame it gets. The chip drops a frame when its memory is full, so a careless driver loses frames here as it can on real hardware. Writing the model showed three points on which the manufacturer's datasheet says nothing, and the board now answers each by name. Loopback, power saving, wake-up and flow control are not built: a program that asks for one is stopped and told so.

