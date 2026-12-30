# CHANGELOG shard — SEMULITH-RP-0020 … SEMULITH-RP-0020

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-RP-0020 (leaf MCU-RP2040.1 slice b) — Programs for the Arm processor as text

The crate `semulith-armv6m` has an assembler, and its inverse. Both read the instruction table from which the engine is made, so none of the three can know
an instruction that the others do not. A program can have labels, constants in pools, data and small sums.

The text of each instruction was given to LLVM's assembler: 112,593 are the same and none is different. One mistake was found that way and is
repaired. 92 mistakes were planted, and the tests noticed all of them.

A processor can also make a step without letting time go on. The chip then says how long it took, because its bus is slower for some devices.

