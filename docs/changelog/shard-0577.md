# CHANGELOG shard — SEMULITH-NR-0002 … SEMULITH-NR-0002

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-NR-0002 (leaf MCU-NRF52833.2 slice b) — A timer for the micro:bit

The timers of the micro:bit's microcontroller have a model. One counts the periods of a clock of 16 MHz or the calls of a task, in 8, 16, 24 or 32 bits. It tells when it has reached one of
up to six values, can stop or start again by itself then, and keeps its value for a program on request. The contract has 37 rules, and each of 120 changes to
single lines was noticed by a test.

