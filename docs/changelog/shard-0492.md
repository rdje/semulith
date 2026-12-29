# CHANGELOG shard — SEMULITH-P5-0053 … SEMULITH-P5-0053

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P5-0053 (leaf P5-BOARD.21 slice a) — The serial port sends and checks a character bit by bit

A character on a serial line is a start bit, the data, perhaps a parity bit, and one or two stop bits. The second board's serial port now makes all of them as its settings ask, and finds a damaged character itself. Before, the model passed whole characters and the board had to say which one was damaged. Programs see no difference on a good line.

