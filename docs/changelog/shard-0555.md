# CHANGELOG shard — SEMULITH-AV-0001 … SEMULITH-AV-0001

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-AV-0001 (leaf MCU-AVR.1 slice a) — The first processor of eight bits: an engine for the AVR of the Arduino UNO

The microcontroller of the Arduino UNO is Microchip's ATmega328P, and its processor is an AVR. Its engine is a new crate, `semulith-avr`. The 86
instructions stand in `definitions/avr/avre-plus.sexp`, one row each, with the flags as the manual prints them, and a generator makes a function of each
row. It shares its base with the generator for Arm's instructions.

41 tests pass. Each arithmetic instruction runs with every pair of values, and each instruction with every register that it can name. Random
programs gave the same registers and flags as QEMU's Arduino UNO at each of 254,301 states. 3,019 changes were made to the crate one at a time,
and the tests noticed each one that changes what the processor does. The engine is not yet part of a board, and has no dossier yet.

