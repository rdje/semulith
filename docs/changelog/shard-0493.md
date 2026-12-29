# CHANGELOG shard — SEMULITH-P5-0054 … SEMULITH-P5-0054

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P5-0054 (leaf P5-BOARD.21 slice b) — The serial port counts its own clock

The second board's serial port now makes its speed itself: it counts its input clock and divides it by the number a program has set. When a program changes that number, the new speed holds at once, as the data sheet says; before, it waited for the next character. The same hour, a reader who had not written the model found five rules that it still breaks. They are written down and come next.

