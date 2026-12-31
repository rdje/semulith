# CHANGELOG shard — SEMULITH-NR-0013 … SEMULITH-NR-0013

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-NR-0013 (leaf MCU-NRF52833.2 slice m) — The micro:bit's chip can talk over a serial line

A serial line is how a micro:bit writes text to the computer that it is plugged into. Its chip sends and receives without the processor: a program names a place in memory and a length, and
the port moves the bytes by itself. This port has a model now, with its speeds, its parity bit, its one or two stop bits, the two wires that say "wait", and what it reports when a line is
broken or a byte comes too soon. The contract has 72 rules, and each of 373 changes to single lines was noticed by a test.

