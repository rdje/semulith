# CHANGELOG shard — SEMULITH-AV-0019 … SEMULITH-AV-0019

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-AV-0019 (leaf MCU-AVR.4 slice a) — A program for the Arduino UNO runs

A program that was built for the Arduino UNO R3 runs with `semulith board run program.hex --board uno-r3-lab-v0`. The file is the one that the Arduino program or `avr-gcc` writes. What the program prints comes over a serial line
that a terminal reads level by level, so a wrong rate gives rubbish here too, and the command says so.

The book's page "Boards with a microcontroller" has a first program in C and shows its run. 54 changes to single lines and 63 mistakes planted on purpose were all caught. The maker's boot loader is not here: a program begins at
once. Options for the button and for voltages at the analog pins come later, and so does the board's own dossier.

