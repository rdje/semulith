# CHANGELOG shard — SEMULITH-P7-0009 … SEMULITH-P7-0008

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P7-0009 (leaf P7-COMPUTER.3 slice a) — Linux works on files and compiles a program

The third board now does useful work. Linux unpacks 1,020 files, searches and sorts them, and builds a C program from source with a compiler that runs on the machine. Your own computer does the same work with its own tools, and both must print the same lines.

## SEMULITH-P7-0008 (leaf P7-COMPUTER.2 slice g) — Linux starts from a disk and keeps its files

On the third board Linux now starts from a disk instead of from memory. We switch the machine on three times with the same disk: it writes files, finds them again after the power was off, fills the disk, and copes with a disk that can only be read. The host then checks the disk without our model, and finds the file system sound and every byte as computed beforehand.

