# CHANGELOG shard — SEMULITH-NR-0004 … SEMULITH-NR-0004

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-NR-0004 (leaf MCU-NRF52833.2 slice d) — Lights and buttons of the micro:bit

The micro:bit shows its pictures by switching pins, and its buttons are read by them. The two ports of its microcontroller have a model now, with 42 pins. Each pin can be an output of eight
kinds or an input with a pull, and can wait for a level, which even wakes a chip that sleeps deeply. The contract has 25 rules, and each of 124 changes to single
lines was noticed by a test. One of my own checks had been too weak to tell two devices apart; the wrong device that belongs to it showed this at the first run.

