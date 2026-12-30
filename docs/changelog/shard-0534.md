# CHANGELOG shard — SEMULITH-RP-0001 … SEMULITH-RP-0001

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-RP-0001 (leaf MCU-RP2040.1 slice a) — The first Arm processor: an engine for the Cortex-M0+

Arm's Cortex-M0+ is the processor of Raspberry Pi's RP2040 and of many other microcontrollers. Its engine is a new crate, `semulith-armv6m`. The 86
instructions stand in `definitions/arm/v6m.sexp`, one row each, and a generator makes a function of each row. Exceptions, the interrupt controller, the
timer and the protection of memory are there too.

65 tests pass, one of which compares every 16-bit instruction with a second reading of the manual. Random programs gave the same registers as
QEMU's processors at each of 15,393,049 steps. 2,597 changes were made to the crate one at a time, and the tests noticed each one that changes
what the processor does. The engine is not yet part of a board, and has no dossier yet.

