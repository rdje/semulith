# CHANGELOG shard — SEMULITH-P5-0028 … SEMULITH-P5-0028

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P5-0028 (leaf P5-BOARD.5 slice b) — the board runs its first programs

The network board is now a machine: the processor, 2 GiB of memory and the serial port, joined by an address map generated from the board's definition. One test program prints a line on the console and another echoes what it receives. The 204 laboratory programs that inject no fault run on the board too, and every step matches the laboratory. The network chip has no model yet, so a program that reaches it is stopped and told so.

