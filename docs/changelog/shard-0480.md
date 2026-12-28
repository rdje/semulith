# CHANGELOG shard — SEMULITH-P5-0048 … SEMULITH-P5-0047

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P5-0048 (leaf P5-BOARD.15 slice g) — any program runs on the second board

`semulith board run --board virtboard-lab-v0` runs a file on the board with a clock. The program says itself whether it passed, and that is the command's exit code. An example that sleeps on the timer is in the board's dossier.

## SEMULITH-P5-0047 (leaf P5-BOARD.15 slice f) — a second board, with a clock

The new board has 128 MiB of memory, a serial port, a timer and a device by which a program ends its run, at the addresses QEMU uses. A program on it can sleep until the timer wakes it, and can say whether it passed. Every run is the same, tick for tick. 203 of the laboratory's 210 programs run on it unchanged. It runs from Rust; the command comes next.

