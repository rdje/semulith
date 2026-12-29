# CHANGELOG shard — SEMULITH-P6-0008 … SEMULITH-P6-0006

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P6-0008 (leaf P6-LINUX.7) — What Linux complains about has an owner

When Linux boots it says what it does not like about the machine. Each of its five complaints now stands in a document with its cause, the part of the machine it belongs to, and the place that states the fact. A new complaint, one that nobody has explained, refuses the run. The one real failure met so far, a register the processor lacked, is on record the same way.

## SEMULITH-P6-0007 (leaf P6-LINUX.5) — Programs under Linux share the modelled processor, counted on the processor

Linux runs several programs on one processor by letting a timer interrupt them. The board's command now counts how often that happens by watching the processor itself, without asking Linux. The run must show it at least a stated number of times.

## SEMULITH-P6-0006 (leaf P6-LINUX.2) — The firmware below Linux answers as its specification says

A small program now takes Linux's place on the board and calls the firmware's services one by one: version, timer, console, processor state and shutdown. Each answer is compared with the official specification. All 22 calls are answered as it says.

