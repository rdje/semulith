# CHANGELOG shard — SEMULITH-AV-0008 … SEMULITH-AV-0008

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-AV-0008 (leaf MCU-AVR.2 slice f) — A clock that goes on while the Arduino UNO sleeps

Timer 2 of the ATmega328P has a model. It counts like timer 0, and it can take its beat from a watch crystal in place of the clock of the chip. Then it goes on while the rest of the chip sleeps, and wakes it once in a second, so that a
program can keep the time on very little power.

The contract has 29 rules, and 7 of them are points that the data sheet leaves open. One test lets this timer and timer 0 run the same random programs and compares them cycle by cycle. Another one runs random programs on the crystal, with
sleep between them, and has a list of when each store and each flag is due. Each of 136 changes to single lines of the models was noticed by a test.

