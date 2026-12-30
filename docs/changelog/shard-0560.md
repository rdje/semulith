# CHANGELOG shard — SEMULITH-AV-0006 … SEMULITH-AV-0006

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-AV-0006 (leaf MCU-AVR.2 slice d) — The Arduino UNO measures time and makes pulses

Timer 0 of the ATmega328P has a model. It counts what the prescaler gives it, interrupts the program at times that the program chooses, and makes pulses of a chosen width at two pins, with which a lamp glows at half its brightness.

The contract has 38 rules, and 8 of them are points that the data sheet leaves open. A test draws whole rounds of the counter for every mode from the sentences of the data sheet, and compares the counter, both outputs and the flags with the
model clock by clock. Each of 168 changes to single lines of the model was noticed by a test.

