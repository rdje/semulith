# CHANGELOG shard — SEMULITH-NR-0015 … SEMULITH-NR-0014

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-NR-0015 (leaf MCU-NRF52833.2 slice o) — The micro:bit's chip knows its own name

Every chip that leaves the factory carries some words that no program can change: which part it is, how much memory it has, a number that no other chip has, and an address for its radio.
A micro:bit makes its own name out of that number, and the start-up code asks for the version of the chip. These registers have a model now, and the one who builds the chip says what stands
there. The contract has 21 rules, and each of 50 changes to single lines was noticed by a test.

## SEMULITH-NR-0014 (leaf MCU-NRF52833.2 slice n) — A micro:bit program can lock parts of the flash memory

A small program that starts first, a loader, must not be damaged by the programs that run after it. The micro:bit's chip lets it name up to eight regions of the flash memory that nobody
can write, or read, until the next reset. These lists have a model now: a processor that touches a locked page gets a bus fault, and a debugger reads zeros there.
The contract has 29 rules, and each of 52 changes to single lines was noticed by a test.

