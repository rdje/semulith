# CHANGELOG shard — SEMULITH-CO-0007 … SEMULITH-CO-0006

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-CO-0007 (leaf COSIM.5 slice c) — a board beside a design runs 3.2 to 3.5 times as fast

A step of a board whose device runs in another simulator needs five requests. Semulith waited for each answer before it sent the next one. Now it sends the five together, and a step with NEXSIM takes 250 microseconds in place of 805.
Every answer is held against the same rules as before, and every run said the same, word for word. It is still far slower than a model. 28 mistakes planted on purpose were all caught.

## SEMULITH-CO-0006 (leaf COSIM.5 slice b) — NEXSIM changes the inputs of one time together, and behind the design's own work

Two rules of the messages between Semulith and a simulator cannot be seen in any single answer. A small design in SystemVerilog shows them, and the new program `semulith-order` asks a simulator with it. NEXSIM keeps both, 200 times each.
Whoever connects another simulator can ask it the same way. 14 mistakes planted on purpose were all caught.

