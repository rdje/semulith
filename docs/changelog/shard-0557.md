# CHANGELOG shard — SEMULITH-AV-0003 … SEMULITH-AV-0003

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-AV-0003 (leaf MCU-AVR.2 slice a) — The pins of the Arduino UNO

Everything that an Arduino board does to the world goes through the pins of its microcontroller, and so does its lamp. The ports of the ATmega328P have a
model now. A program makes a pin an output or an input, toggles it with a single write, and reads it back one cycle later, as the data sheet draws it.
The contract has 23 rules, a book and a model, and each of 59 changes to single lines of it was noticed by a test.

