# CHANGELOG shard — SEMULITH-RP-0006 … SEMULITH-RP-0005

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-RP-0006 (leaf MCU-RP2040.2 slice e) — The clock generators of the RP2040

Every program for the chip of the Raspberry Pi Pico first sets its clocks. The block that makes them has a model now: ten clocks from two PLLs,
two oscillators and two pins, each with a divider. It revives a system clock that has stopped, and it can measure how fast a clock is. The
contract has 51 rules, a book and a model, and 145 mistakes planted on purpose were all caught. No board uses it yet.

The data sheet contradicts itself in one place: its tables say that a divisor of 0 divides by 65,536, and the maker's own library counts with
16,777,216. The model follows the tables, and the dossier says so.

## SEMULITH-RP-0005 (leaf MCU-RP2040.2 slice d) — The PLL of the RP2040

The chip of the Raspberry Pi Pico makes its 125 MHz out of the 12 MHz of a crystal. The PLL that does this has a model now. A program that asks
for a frequency outside of its limits waits for ever, so the mistake shows. The contract has 23 rules, a book and a model, and 61
mistakes planted on purpose were all caught. No board uses it yet.

