# CHANGELOG shard — SEMULITH-AV-0007 … SEMULITH-AV-0007

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-AV-0007 (leaf MCU-AVR.2 slice e) — The Arduino UNO measures how long a pulse is

Timer 1 of the ATmega328P has a model. It counts to 65,535, makes two pulses whose width a program chooses in steps as fine as that, as a servo motor wants them, and writes down its own count at the moment in which a signal changes. With that a program
measures how long a pulse was.

The contract has 52 rules, and 10 of them are points that the data sheet leaves open. One test draws whole rounds of the counter for every mode from the sentences of the data sheet, and one looks for the edges of random inputs in a list of all
samples. Each of 239 changes to single lines of the model, and of the counter that it shares with timer 0, was noticed by a test.

