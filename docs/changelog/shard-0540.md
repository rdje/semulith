# CHANGELOG shard — SEMULITH-RP-0010 … SEMULITH-RP-0010

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-RP-0010 (leaf MCU-RP2040.2 slice i) — The timer of the RP2040

Programs on the Raspberry Pi Pico take the time from one counter of microseconds, and let four alarms wake them. This timer has a model now:
32 rules, a book, and 64 mistakes planted on purpose, all of them caught. No board uses it yet.

An alarm fires when its time is equal to that of the counter. So a program that asks for a time which has just passed waits for 72 minutes, on
the chip and in the model.

