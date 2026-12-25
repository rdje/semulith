# CHANGELOG shard — SEMULITH-P5-0027 … SEMULITH-P5-0027

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-P5-0027 (leaf P5-BOARD.5 slice a) — the board's serial port has a model

A new crate, `semulith-board`, holds the first device model: the serial port. It is checked against values taken from the manufacturer's manual in October, before the model was written. The manual leaves six points open, and the board now has to answer each of them by name. Characters move only when the program polls the port, so a careless driver loses characters here just as it can on real hardware. No program runs on the board yet; the next step joins the processor, the memory and the devices.

