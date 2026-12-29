# CHANGELOG shard — SEMULITH-P6-0005 … SEMULITH-P6-0004

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P6-0005 (leaf P6-LINUX.3) — What Linux expects at its first instruction is written down and checked

The kernel's own documentation says in which state it must be started. Those requirements are now a contract, and a new check stops the board at the kernel's first instruction and judges the processor and the memory there. All six requirements hold. A run can also be stopped at any address, and the machine saved to files.

## SEMULITH-P6-0004 (leaf P6-LINUX.4 slice b) — You can type to a program on a modelled board

A person can now type to a program while it runs on a board, for example in the Linux shell. The command writes down what was typed and when, so the same session can be played again exactly.

