# CHANGELOG shard — SEMULITH-P7-0005 … SEMULITH-P7-0005

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P7-0005 (leaf P7-COMPUTER.2 slice d) — A file on your computer is the machine's disk

`semulith board run program.elf --board computer-lab-v0 --disk my.img` runs a program on the third board, and `my.img` is its disk. What the program writes and flushes is in the file when the command ends, and the next run finds it. What it forgot to flush is lost, as on a real machine, and the command says so. The file is replaced in one move, so a run that is cut off never leaves half a disk.

