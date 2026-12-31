# CHANGELOG shard — SEMULITH-NR-0003 … SEMULITH-NR-0003

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-NR-0003 (leaf MCU-NRF52833.2 slice c) — Devices of the micro:bit start each other

A special part of the micro:bit's microcontroller lets one device start another while the processor sleeps: a button can start a timer, and the timer a measurement. This interconnect has a
model. It has 32 channels, twelve of which are wired for good, and six groups that a task switches on and off together. The contract has 21 rules, and each of 65 changes to
single lines was noticed by a test.

