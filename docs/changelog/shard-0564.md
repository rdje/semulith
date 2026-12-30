# CHANGELOG shard — SEMULITH-AV-0010 … SEMULITH-AV-0010

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-AV-0010 (leaf MCU-AVR.2 slice h) — The Arduino UNO can sleep

The clock of the ATmega328P has a model, with everything that stops it. Fuses choose where the clock comes from and how long it needs to start. A program can divide it by up to 256, switch single modules off, or put the chip to sleep in six ways, from a short
pause of the processor to a state in which only a pin, the two wires or the watchdog can wake it. That is how a thermometer with a small battery runs for years.

The contract has 45 rules, and 12 of them are points that the data sheet leaves open. The tests have the tables of the data sheet a second time, row by row, and go through all 256 values of the fuse byte and every way to sleep with every cause to wake up.
Each of 225 changes to single lines of the model was noticed by a test.

