# CHANGELOG shard — SEMULITH-NR-0009 … SEMULITH-NR-0009

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-NR-0009 (leaf MCU-NRF52833.2 slice i) — The micro:bit can measure how warm its chip is

The chip of the micro:bit has a sensor for its own temperature. A program starts a measurement, and 36 microseconds later it reads the result in quarters of a degree. The model of this device takes the
temperature from the board. The specification names seventeen registers for a correction, but gives no formula for them; the book says what the model does instead. The contract has 29 rules, and each
of 47 changes to single lines was noticed by a test.

