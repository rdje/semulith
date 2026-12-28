# CHANGELOG shard — SEMULITH-P4-0453 … SEMULITH-P4-0453

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P4-0453 (leaf P4-SYSTEM.26 slice c) — the register that Linux's firmware asks for, and 42 cases to measure again

Our trial with Linux stopped on one missing register, `mcountinhibit`. The processor now has it: it reads zero, since this processor never pauses a counter. The register is part of the table that every recorded comparison
with the reference model depends on, so all 42 recorded results were withdrawn and the 42 comparisons declared again. They run in the next step, and until then the processor's report reads `incomplete`.

The processor also learns that a device can write to memory by itself, as a disk does. If that happens while a program is about to take a lock in the same place, the attempt now fails, as the architecture demands.

