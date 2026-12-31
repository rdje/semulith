# CHANGELOG shard — SEMULITH-NR-0021 … SEMULITH-LC-0059

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-NR-0021 (leaf MCU-NRF52833.2 slice r) — A micro:bit program can watch its memory

A program that writes where it should not is hard to find. The micro:bit's chip can watch parts of its memory and of its devices, and interrupts the program as soon as the processor
reads or writes there. Nordic's library for the radio protects itself in this way. The unit that does it has a model now, and the chip has the unit.
The contract has 38 rules, and each of 113 changes to single lines was noticed by a test.

## SEMULITH-LC-0059 (leaf LIVE-CONTAINMENT.7) — What a model needs stands beside the model

For each model the project records which kinds of information it needs, and which document covers them. These rows stood in one table for all 79 models, and the table was nearly full. Each model has its own file for
them now, `profiles/UNIT/category-needs.sexp`, and a new model no longer touches a shared one. The rows are the same.

