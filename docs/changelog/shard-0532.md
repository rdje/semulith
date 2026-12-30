# CHANGELOG shard — SEMULITH-FE-0009 … SEMULITH-XTASK-0122

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-FE-0009 (leaf MCU-FE310.3 slice a) — The memory beside the chip that holds its programs

A microcontroller takes its programs from a small memory beside it, over a serial interface. That memory has a model now, with 39 rules from the
data sheet of a part of its kind. Writes take their real time, and a program that does not wait for them gets nothing. 72 mistakes planted on
purpose were all caught. The data sheet of the very part on the HiFive1 Rev B is asked for.

## SEMULITH-XTASK-0122 (leaf XTASK.34) — A busy computer no longer looks like an endless loop

The checks before a commit end a program that never finishes. They judged that by the clock, after seconds, so on a very busy computer they ended good programs too and refused a good commit. They wait half an hour now. Where a check looks for an endless loop on purpose, it counts the processor time that the loop uses.

