# CHANGELOG shard — SEMULITH-ARM-0004 … SEMULITH-ARM-0004

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-ARM-0004 (leaf ARM-ALL.2 slice c) — The Cortex-M4 calculates with floating point

The Cortex-M4 of the micro:bit has a unit for numbers of single precision, and most programs in C use it. Its 53 encodings complete the engine: all 385 of the
processor are there. An interrupt saves the unit's registers at once, or only when its own program uses them, as a program chooses.

The arithmetic was held against the Arm processor of the computer this was written on: 25 million cases gave the same results and flags. Random programs with the
unit gave the same 50 registers as QEMU's Cortex-M4 at each of 14,446,244 states. 3,074 changes were made to the new lines one at a time, and the tests
noticed each one that changes what the processor does. No board has the processor yet; the devices of the micro:bit's chip come next.

