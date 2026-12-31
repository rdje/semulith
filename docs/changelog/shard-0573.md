# CHANGELOG shard — SEMULITH-AV-0020 … SEMULITH-AV-0020

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-AV-0020 (leaf MCU-AVR.1 slice c) — The processor of the Arduino UNO is a unit

`avre-plus-lab-v0` is Microchip's AVR processor as it stands in the ATmega328P. The engine was there, and a chip and a board run on it; now it has a dossier and a book. 47 rules say what it does, and where: 12 of them
answer something that Microchip's manuals leave open.

21 small programs hold it to that. What each of their 373 steps changes was worked out by hand before the program ran, with every register, flag, byte and cycle, and the engine agreed in all of them. 45 mistakes were planted in
these tests, and all were caught. Of 490 changes in the engine, one in six of all that were made for its first step, the
21 programs alone noticed 288; the other tests of the crate notice all of them. 600 new random programs, 1,117,670 steps, do the same on QEMU.

The book has a page for trying single instructions: a short program that you can change and run.

