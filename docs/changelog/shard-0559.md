# CHANGELOG shard — SEMULITH-AV-0005 … SEMULITH-AV-0005

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-AV-0005 (leaf MCU-AVR.2 slice c) — What the timers of the Arduino UNO count

At 16 MHz a timer of eight bits that counted every cycle would be full after 16 microseconds. So two timers of the ATmega328P share a prescaler: they count every
8th, 64th, 256th or 1024th cycle, or the edges of a pin. It has a model now, with the register that sets it back and can hold it, so that a program
starts both timers together. The contract has 18 rules, and each of 74 changes to single lines of the model was noticed by a test.

