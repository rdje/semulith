# CHANGELOG shard — SEMULITH-NR-0007 … SEMULITH-NR-0007

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-NR-0007 (leaf MCU-NRF52833.2 slice g) — A program for the micro:bit that hangs is ended by the watchdog

The chip of the micro:bit has a watchdog: a counter that resets the chip at its end. A program that works asks for more time again and again, and up to eight parts of it can be watched at once.
This device has a model now. It can rest while the processor sleeps, and it can give the program a last interrupt just before the reset. The contract has 39 rules, and each of 67
changes to single lines was noticed by a test.

