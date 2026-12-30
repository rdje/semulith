# CHANGELOG shard — SEMULITH-P7-0010 … SEMULITH-P4-0456

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P7-0010 (leaf P7-COMPUTER.3 slice b) — a database survives a power failure

Linux on the third board now runs a real database. We cut the power in the middle of its work, switched the machine on again, and everything that it had confirmed was there: 117 transactions, not one lost.

## SEMULITH-P4-0456 (leaf P4-SYSTEM.26 slice g) — the engine works a third less for each instruction

Every instruction costs the host about 32% less work. The engine now remembers what an instruction word means instead of working it out each time, and it stopped copying the whole register file at every step. Nothing else changed: Linux starts from its disk three times as before, with the same consoles, the same step counts and the same disk, to the byte.

