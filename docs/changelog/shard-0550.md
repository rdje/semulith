# CHANGELOG shard — SEMULITH-RP-0022 … SEMULITH-RP-0022

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-RP-0022 (leaf MCU-RP2040.3 slice b) — The RP2040 starts programs from its flash memory

The chip has a boot program now, 1,344 bytes, written from the data sheet. It reads the start of the flash memory, checks it, and starts it. It lets the second processor
wait until the first one launches it, and it offers the functions for bits, for memory and for writing the flash memory that programs look up there.

It is not the program of the real chip: a part of that one may be used on a real RP2040 only. Who has a chip can put its ROM in. With the project's own there is no USB
and no arithmetic for numbers with a fraction.

Each instruction was changed in turn. The tests noticed 636 of 636 changes that matter. Two mistakes came to light, one here and one in the chip, and both are repaired.

