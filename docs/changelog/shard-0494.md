# CHANGELOG shard — SEMULITH-P5-0055 … SEMULITH-P5-0055

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P5-0055 (leaf P5-BOARD.22) — The serial port keeps its own time

The second board's serial port now sends and hears bit by bit, by its own clock, as the real part does. Before, the board told it when a character had passed, and that was too coarse: an interrupt that the data sheet delays came at once, and a time-out could come too early. A reader who had not written the model found this, and three more rules it broke, while every check passed. Each now has a check that failed before. Linux boots on the new port.

