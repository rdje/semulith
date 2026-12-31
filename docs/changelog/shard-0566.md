# CHANGELOG shard — SEMULITH-AV-0012 … SEMULITH-AV-0012

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-AV-0012 (leaf MCU-AVR.2 slice j) — The Arduino UNO remembers without a supply

The EEPROM of the ATmega328P has a model: 1024 bytes that stay when the supply goes, where a program keeps its settings. To read a byte stops the processor for four cycles. To write one takes 3.3 milliseconds, in which the program goes on, and a sequence of
two stores within four cycles protects the bytes from a program that has lost its way.

The contract has 37 rules, and 14 of them are points that the data sheet leaves open. In the tests random programs with 120,000 steps in all read, write and reset beside a list of bytes that is kept apart.
Each of 104 changes to single lines of the model was noticed by a test.

