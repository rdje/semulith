# CHANGELOG shard — SEMULITH-P5-0046 … SEMULITH-P5-0046

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P5-0046 (leaf P5-BOARD.15 slice d) — a program can say that it has finished

On the first board a program can only stop by doing nothing for ever. The next board gets a small device to which a program writes one number: finished, failed with a code, or start again. It behaves as the same device in QEMU, with 13 rules, each tested on the model and on a deliberately broken one. All parts of the next board now exist.

