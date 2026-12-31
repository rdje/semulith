# CHANGELOG shard — SEMULITH-NR-0012 … SEMULITH-NR-0012

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-NR-0012 (leaf MCU-NRF52833.2 slice l) — A program can write into the micro:bit's flash memory

The micro:bit keeps its program in flash memory, and a program can change that memory itself: to keep a setting without power, or to load a new program. The flash and its controller have a
model now. A write can only turn ones into zeros, an erase sets a whole page of 4 KiB to ones, and both take the time that they take in the chip, while a program in the flash stands still.
The contract has 49 rules, and each of 142 changes to single lines was noticed by a test.

