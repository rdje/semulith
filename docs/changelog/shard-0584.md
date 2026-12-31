# CHANGELOG shard — SEMULITH-NR-0008 … SEMULITH-NR-0008

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-NR-0008 (leaf MCU-NRF52833.2 slice h) — Games on the micro:bit can roll dice, and every run can be repeated

The chip of the micro:bit makes random numbers from thermal noise. The model of this device takes them from a seed, so the same run can be repeated exactly. **They are not secret**: a key
that a program makes from them can be computed by anybody who knows the seed. The contract has 29 rules, and each of 41 changes to single lines was noticed by a test.

