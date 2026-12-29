# CHANGELOG shard — SEMULITH-P7-0004 … SEMULITH-P7-0003

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P7-0004 (leaf P7-COMPUTER.2 slice c) — A machine with a disk

The third board is the second one with an interrupt controller and a disk. A program can ask the disk for a block, go to sleep, and be woken when it is there. The disk writes memory by itself, and the processor hears of each write, so that a lock taken at that moment cannot go wrong. After a restart the disk still has everything; after a loss of power it has what was flushed. Every run is the same, tick for tick, and 37 mistakes planted on purpose were all caught. The board runs programs from Rust; the command for it comes next.

## SEMULITH-P7-0003 (leaf P7-COMPUTER.2 slice b) — A disk, for the machine that keeps its files

The laboratory's machines forget everything when they are switched off. This is the disk that will change that: the simple one that virtual machines offer, for which Linux has a driver. It has a written contract of 58 rules, a book and a model. The model met all 26 predictions at once, agrees with a plain second account over 20,000 random requests, survives a queue full of nonsense, and catches 93 mistakes planted on purpose. What a program writes and does not flush is lost when the power goes, as on a real disk. No board uses it yet; the one that will comes next.

