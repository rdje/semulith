# CHANGELOG shard — SEMULITH-NR-0010 … SEMULITH-NR-0010

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-NR-0010 (leaf MCU-NRF52833.2 slice j) — A program for the micro:bit can ask why the chip was reset

The chip of the micro:bit has a power control, and it has a model now. It warns a program before the battery is empty, turns sections of the memory off, and puts the chip into its deepest sleep.
After a reset it says why it came, and two bytes outlive the reset: with them a program leaves a message for the next start. The contract has 54 rules, and each of 202 changes to single
lines was noticed by a test.

