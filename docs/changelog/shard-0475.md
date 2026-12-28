# CHANGELOG shard — SEMULITH-P5-0044 … SEMULITH-P5-0044

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P5-0044 (leaf P5-BOARD.15 slice b) — the next board's serial port has a model

The 16550 now works: it sends and receives through its two 16-character buffers, raises its interrupts in the documented order, and passes the self-test by which drivers recognise the part. Each of its 46 rules is tested on the model and on a deliberately broken port. No board uses it yet; the timer comes next.

