# CHANGELOG shard — SEMULITH-AV-0011 … SEMULITH-AV-0011

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-AV-0011 (leaf MCU-AVR.2 slice i) — The Arduino UNO starts anew when a program hangs

What resets the ATmega328P has a model: the supply when it comes, a supply that falls too low, the button at the pin RESET, and the watchdog. Each leaves a flag, so that a program can see why it starts. The watchdog is a timer with a clock of its own that a
program has to restart now and then. If it does not, the watchdog warns it with an interrupt, or resets the chip, or does both in turn, after 16 milliseconds at the earliest and 8 seconds at the latest.

The contract has 36 rules, and 10 of them are points that the data sheet leaves open. In the tests 400 random programs run beside a list of the times at which each restarted its watchdog, and 200 chips get random supplies and levels at the pin.
Each of 161 changes to single lines of the model was noticed by a test.

