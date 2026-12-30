# CHANGELOG shard — SEMULITH-AV-0004 … SEMULITH-AV-0004

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-AV-0004 (leaf MCU-AVR.2 slice b) — A button interrupts the Arduino UNO

A button at a pin can now interrupt a program of the ATmega328P, or wake the chip from its sleep. Two of its pins have an interrupt of their own, for an edge or a low
level, and 23 pins share three that come with any change. The model sets each flag in the clock cycle that the data sheet's timing diagram shows.
The contract has 27 rules, and each of 75 changes to single lines of the model was noticed by a test. The data sheet contradicts itself on one point:
one chapter says that an edge wakes the chip from a deep sleep, and another that only a low level does.

