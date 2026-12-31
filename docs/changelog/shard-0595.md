# CHANGELOG shard — SEMULITH-NR-0017 … SEMULITH-NR-0017

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-NR-0017 (leaf MCU-NRF52833.2 slice q) — The micro:bit's chip talks to sensors over two wires

Sensors on a board often share two wires with the chip, the bus that is called I2C. The master of that bus has a model now, line by line: it sends an address, a device answers or does
not, and bytes go one way or the other between the wires and the memory. A device may hold the clock back while it thinks. The contract has 76 rules, and each of 251 changes
to single lines was noticed by a test.

