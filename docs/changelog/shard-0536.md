# CHANGELOG shard — SEMULITH-RP-0004 … SEMULITH-RP-0003

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-RP-0004 (leaf MCU-RP2040.2 slice c) — The ring oscillator of the RP2040

The chip of the Raspberry Pi Pico starts with a clock that needs no crystal, a ring of up to eight stages. It has a model now, with the settings
that make it faster, its divider, its pause and its random bits, which are the same in each run so that a run can be repeated. The contract has
43 rules, a book and a model, and 101 mistakes planted on purpose were all caught. No board uses it yet.

## SEMULITH-RP-0003 (leaf MCU-RP2040.2 slice b) — The crystal oscillator of the RP2040

The exact clock of the Raspberry Pi Pico's chip comes from a crystal of 12 MHz. Its oscillator has a model now: a program starts it, waits until it
is stable, and can pause it until an interrupt wakes it. The contract has 33 rules, a book and a model, and 76 mistakes planted on
purpose were all caught. No board uses it yet.

