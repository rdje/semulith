# CHANGELOG shard — SEMULITH-RP-0013 … SEMULITH-P7-0017

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-RP-0013 (leaf MCU-RP2040.2 slice l) — The interface of the RP2040 to its flash memory

The Raspberry Pi Pico has no program memory of its own: every program comes over a few wires from a chip beside it. The block that speaks over
them has a model now. A program can send commands by hand through two queues, as the boot ROM of the chip does, or simply read an address, and the
block makes the whole transfer. The contract has 82 rules, a book and a model, and 195 mistakes planted on purpose were all caught.

The flash memory that was written for the FE310 answers it without a change: it is read in six ways, erased, and written. No board uses the block yet.

## SEMULITH-P7-0017 (leaf P7-COMPUTER.5 slice a) — Linux restarts, and only the disk remembers

Linux on the third board can now restart the whole machine while it is busy with its disk and its network. We compared each start with a fresh one from power-on, and they are the same to the byte. The only thing that outlives a restart is the disk, as it should be.

