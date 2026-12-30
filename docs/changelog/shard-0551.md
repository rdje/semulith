# CHANGELOG shard — SEMULITH-RP-0023 … SEMULITH-RP-0023

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-RP-0023 (leaf MCU-RP2040.4 slice a) — A program for the Raspberry Pi Pico runs

A program that was built for the Raspberry Pi Pico runs with `semulith board run program.elf --board pico-lab-v0`. The board starts it as the real one does: from its flash memory,
over the chip's boot program. What it prints comes over a serial line that a terminal reads level by level, so a wrong rate gives rubbish here too, and the command says so.

Three programs of Zephyr, an operating system for small machines, run on it as its project built them for the real board: a greeting, the dining philosophers, and a
shell that answers what one types. 141 mistakes planted on purpose were all caught. USB is not there yet, and the board's own dossier comes next.

