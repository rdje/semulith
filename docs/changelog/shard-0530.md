# CHANGELOG shard — SEMULITH-CO-0008 … SEMULITH-CO-0008

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-CO-0008 (leaf COSIM.7) — two descriptions of any design are compared, edge by edge

`semulith-compare` starts two simulators that have a design of the same name, gives both the same random inputs, and stops at the first edge at which an output differs. It needs to know nothing of the design. The book's chapter "A design beside a model" shows how it is used.
18 mistakes planted in a timer were all found with four runs of 20,000 edges. One run found 99 in 100.

