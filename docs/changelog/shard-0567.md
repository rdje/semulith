# CHANGELOG shard — SEMULITH-AV-0013 … SEMULITH-AV-0013

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-AV-0013 (leaf MCU-AVR.2 slice k) — The Arduino UNO can reach a memory card

The SPI port of the ATmega328P has a model. Memory cards, displays and many sensors are connected this way: one chip gives a clock, and with each period of it a bit goes in each direction. The model is a master or a slave, has the four modes of the clock and
both orders of the bits, and becomes a slave by itself when another master wants to speak.

The contract has 35 rules, and 13 of them are points that the data sheet leaves open. The tests compare each cycle of a byte with the two figures of the data sheet in all 64 settings, and two models exchange bytes with each other at every rate that a slave can follow.
Each of 153 changes to single lines of the model was noticed by a test.

