# CHANGELOG shard — SEMULITH-NR-0022 … SEMULITH-NR-0022

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-NR-0022 (leaf MCU-NRF52833.2 slice s) — MicroPython runs on the micro:bit

The original MicroPython of the micro:bit V2 runs, unchanged, from its `.hex` file. It greets, and answers what you type: it calculates, shows a heart on the display, and tells the
temperature and how the board is held. "Using Semulith" in the book says how to start it.

What was missing was the part of the chip that measures a voltage, the analog-to-digital converter. It has a model now, and the chip has it: eight inputs and two supplies, one channel or eight in
turn, the difference of two pins, averages, limits, and the results straight into the memory. The contract has 72 rules, and each of 277 changes to single lines was noticed by a test.
Music, speech and the radio are not there yet: they need parts of the chip that have no model.

