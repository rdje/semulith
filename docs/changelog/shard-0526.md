# CHANGELOG shard — SEMULITH-CO-0003 … SEMULITH-CO-0003

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-CO-0003 (leaf COSIM.3) — A model and a design of one timer run side by side and agree

The timer that Semulith and NEXSIM each build from one text exists here twice: as a model, and as a design with registers and a clock. The new program
`semulith-timer` runs both in two processes and compares every output behind every clock edge. They agree over 20,000 random steps, 43,108 edges, and a second run gives the
same answers word for word. 66 mistakes planted in the model, the design and the comparison were all caught. The same program will compare NEXSIM's timer.

