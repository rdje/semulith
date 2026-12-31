# CHANGELOG shard — SEMULITH-NR-0018 … SEMULITH-NR-0018

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-NR-0018 (leaf MCU-NRF52833.4 slice a) — The micro:bit's motion sensor has a model

A micro:bit knows how it is held and where north is. A sensor of its own on the board measures that, and the chip asks it over two wires. This sensor has a model now. It takes what the
world does to the board, a push or a turn or a magnet, and answers with the numbers that the real one would give at the chosen range and rate. It can keep up to 32 measurements, and
can call the chip when something moves. The contract has 85 rules, and each of 675 changes to single lines was noticed by a test.

