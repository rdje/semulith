# CHANGELOG shard — SEMULITH-ARM-0002 … SEMULITH-ARM-0002

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-ARM-0002 (leaf ARM-ALL.2 slice a) — The processor of the micro:bit: an engine for the Cortex-M3 and M4

Arm's Cortex-M4 is the processor of the micro:bit V2 and of many other boards. Its engine is a new crate, `semulith-armv7m`. The 266 encodings for whole
numbers stand in `definitions/arm/v7m/`, and a generator makes a function of each. Exceptions with priorities and faults, two stacks, privilege, the
protection of memory and the addresses of single bits are there too.

96 tests pass, and one of them holds a second reading of the manual against the engine. Random programs gave the same registers as QEMU's Cortex-M4 at
each of 11,810,129 states. 9,236 changes were made to the crate one at a time, and the tests noticed each one that changes what the processor does.

One mistake that this work found was in the engine of the Cortex-M0+ as well, and is repaired there: without a reference clock, a bit of the timer's control
register has to read 1 from the reset on. No board has the new processor yet. The instructions for signal processing and floating point follow.

