# CHANGELOG shard — SEMULITH-RP-0019 … SEMULITH-RP-0019

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-RP-0019 (leaf MCU-RP2040.2 slice r) — A flash memory that is read without being told to

A microcontroller that runs its program from a serial flash memory sends a command and an address for each read. The Raspberry Pi Pico leaves the command
out: one read tells the memory that the next one is a read too. The model of such a memory can do that now, if the type of memory can, and it leaves that
state in the way the Pico's boot program asks for. 100 mistakes planted on purpose were all caught. The data sheet of the very memory on a Pico is asked for.

