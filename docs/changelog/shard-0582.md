# CHANGELOG shard — SEMULITH-NR-0006 … SEMULITH-NR-0006

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-NR-0006 (leaf MCU-NRF52833.2 slice f) — The micro:bit can sleep until a chosen moment

A program that has nothing to do lets the chip sleep, and one of three slow counters wakes it. These real-time counters have a model. They follow a clock of 32,768 Hz, also while everything else
rests, and each task takes effect at the edge of that clock which the product specification draws. The contract has 38 rules, and each of 105 changes to single lines was
noticed by a test. In one place the specification's text and its drawing do not agree; the book names it.

