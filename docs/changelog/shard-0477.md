# CHANGELOG shard — SEMULITH-P4-0451 … SEMULITH-P4-0451

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P4-0451 (leaf P4-SYSTEM.26 slice a) — the processor model runs about 70 times faster

The processor model executed about 0.2 million instructions a second. Booting Linux takes far more than that allows. Most of the time went into looking up registers and instructions by name, again and again; they are now looked up once, and the model executes about 13 million a second. On 2.4 million steps of random programs, the old and the new model did exactly the same. This opens version 3 of the processor: its recorded tests are run again before it is accepted, and until then the processor and the board that uses it read as experimental.

