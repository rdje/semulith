# CHANGELOG shard — SEMULITH-NR-0005 … SEMULITH-NR-0005

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-NR-0005 (leaf MCU-NRF52833.2 slice e) — A pin of the micro:bit that moves by itself

Together with the interconnect, this device moves pins without the processor: a timer can switch a light at an exact moment, and an edge at a pin can start a measurement. Each of its eight
channels is an event for an edge, or three tasks that set, clear or toggle a pin. The contract has 34 rules, and each of 93 changes to single lines was noticed by a test.

