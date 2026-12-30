# CHANGELOG shard — SEMULITH-CO-0002 … SEMULITH-CO-0001

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-CO-0002 (leaf COSIM.2) — Semulith can speak to an event-driven simulator

The crate `semulith-cosim` starts a simulator as a child process, makes the clock for its design, samples the outputs just before each edge, and does bus
accesses. Every answer is held against 13 rules, and an unknown bit is an error where it is sampled. A small stand-in for the simulator, for designs written
in Rust, breaks each rule once in the tests. 106 mistakes planted on purpose were all caught.

## SEMULITH-FE-0007 (leaf MCU-FE310.1 slice a) — One engine for every RISC-V hart

The engine that runs the 64-bit processor runs any RISC-V hart from its data now: width, instruction table, registers, protection of memory. The first
other one is the 32-bit processor of SiFive's FE310 microcontroller, in the next slice. A Linux start of 400,000,000 steps is the same to the byte, and
takes the host 4 % more instructions.

## SEMULITH-CO-0001 (leaf COSIM.1) — A design in an event-driven simulator, beside a model or in its place

The user asked that Semulith and NEXSIM, an event-driven simulator, run together. The two agreed on a list of messages and on the text of a first block that each
builds alone. Semulith leads and owns the time; the simulator runs as a child process and answers. Outputs are sampled just before an edge, and an unknown
value is an error, never a 0. The new tree `COSIM` plans our side, the comparison, a design on a board, and published RTL as the judge of a model.

