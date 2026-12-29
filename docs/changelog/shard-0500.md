# CHANGELOG shard — SEMULITH-P7-0002 … SEMULITH-P7-0002

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P7-0002 (leaf P7-COMPUTER.2 slice a) — An interrupt controller, for the machine with a disk

A disk works while the processor does something else, and then has to say that it is done. RISC-V's interrupt controller carries that message. It now has a written contract of 30 rules, a book and a model, tested on the rules, on a second plain account of the same behaviour, and with 40 mistakes planted on purpose, all of them caught. No board uses it yet; the disk comes next.

