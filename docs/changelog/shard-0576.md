# CHANGELOG shard — SEMULITH-NR-0001 … SEMULITH-NR-0001

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-NR-0001 (leaf MCU-NRF52833.2 slice a) — The first part of the micro:bit

The micro:bit V2 is the next board, and its microcontroller, Nordic's nRF52833, gets its devices one by one. All of them work alike: a program starts a task, and the
device answers with an event, which can interrupt. This is now one module that every device of the chip will use, and the smallest device is there with it: the event generator,
with which programs interrupt themselves. The contract has 17 rules, and each of 74 changes to single lines of the two modules was noticed by a test.

